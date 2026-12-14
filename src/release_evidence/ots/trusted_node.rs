//! Selected Bitcoin Core active-chain verification; no consensus implementation.
//! Public evidence never contains private RPC credentials or their file pins.
use super::header;
use crate::{CancellationToken,Result};
use crate::destination::{invalid,cancelled,local};
use crate::frame_io::{identity,ensure_canonical_directory};
use crate::audio_inspection::{AudioToolPin,AudioInspectionConfiguration,process::{GroupPolicy,run_tool_isolated_with_limits_guarded}};
use crate::provider::require_sha256;
use serde::{Serialize,Deserialize};
use serde_json::Value;
use std::{path::{Path,PathBuf},ffi::OsString,time::Instant};

pub const SOURCE_REVISION:&str="110183746150428e6385880c79f8c5733b1361ba";
const GENESIS:&str="000000000019d6689c085ae165831e934ff763ae46a2a6c172b3f1b60a8ce26f";
/// Private caller input only: intentionally no Serialize or Debug.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Credentials{pub file:PathBuf,pub sha256:String}
/// One explicit trusted local full-node deployment; not generic remote RPC.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Request{
    pub schema:String,pub selected_header:header::Request,pub bitcoin_cli:AudioToolPin,
    pub credentials:Credentials,pub rpc_port:u16,pub trust_reference:String,
    pub acknowledge_loopback_rpc:bool,pub required_confirmations:u32,
    pub timeout_milliseconds:u64,pub work_directory:PathBuf,
}
#[derive(Debug,Clone,PartialEq,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ChainObservation{
    pub blocks:u32,pub headers:u32,pub best_block_hash:String,pub chain_work:String,
    pub initial_block_download:bool,pub verification_progress:f64,
}
#[derive(Debug,Clone,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Capture{pub operation:String,pub stdout_sha256:String,pub stdout_bytes:u64}
#[derive(Debug,Clone,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Report{
    pub schema:String,pub header_verification:header::Report,pub chain_before:ChainObservation,
    pub chain_after:ChainObservation,pub confirmed_height:u32,pub bitcoin_block_hash:String,
    pub confirmations:u32,pub required_confirmations:u32,pub header_time_unix_seconds:u32,
    pub client_sha256:String,pub client_version_line:String,pub adapter_reference_revision:String,
    pub trust_reference:String,pub chain_verification:String,pub timestamp_state:String,
    pub observed_at:chrono::DateTime<chrono::Utc>,pub captures:Vec<Capture>,
    pub accurate_utc_established:bool,pub creator_ownership_established:bool,
    pub native_qualified:bool,pub publication_authority:bool,
}
fn normalized(p:&Path)->bool{p.is_absolute()&&p.to_str().is_some_and(|s|s.len()<=4096&&!s.chars().any(char::is_control))
    &&!p.components().any(|c|matches!(c,std::path::Component::CurDir|std::path::Component::ParentDir))}
impl Request{
    pub fn from_json_slice(bytes:&[u8])->Result<Self>{
        if bytes.len()>65_536{return Err(invalid("trusted node private request exceeds64KiB"));}
        let wire:Value=crate::provider::decode_json(bytes,"private trusted Bitcoin node request")?;
        for p in ["","/selected_header","/selected_header/header","/bitcoin_cli","/credentials"]{
            if !wire.pointer(p).is_some_and(Value::is_object){return Err(invalid("trusted node object records required"));}
        }
        let value:Self=crate::provider::decode_json(bytes,"private trusted Bitcoin node request")?;
        value.validate()?;Ok(value)
    }
    fn validate(&self)->Result<()>{
        self.selected_header.validate()?;
        require_sha256(&self.bitcoin_cli.sha256,"trusted Bitcoin client")?;
        require_sha256(&self.credentials.sha256,"private Bitcoin RPC configuration")?;
        if self.schema!="aniflow.ots-trusted-node-request/v1"||!cfg!(unix)
            ||self.selected_header.header.is_none()||self.bitcoin_cli.version!="28.0.0"
            ||!self.acknowledge_loopback_rpc||self.rpc_port==0
            ||!(6..=100_000).contains(&self.required_confirmations)
            ||!(1..=120_000).contains(&self.timeout_milliseconds)
            ||self.trust_reference.is_empty()||self.trust_reference.len()>128
            ||!self.trust_reference.bytes().all(|b|b.is_ascii_alphanumeric()||b"._-:".contains(&b))
            ||[&self.credentials.file,&self.bitcoin_cli.executable,&self.work_directory].iter().any(|p|!normalized(p)){
            return Err(invalid("trusted node requires explicit local Core28.0 credentials, trust reference, six confirmations and finite timeout"));
        }
        for input in [&self.selected_header.retained_directory,&self.selected_header.header.as_ref().ok_or_else(||invalid("selected header missing"))?.file,
            &self.credentials.file,&self.bitcoin_cli.executable]{
            if self.work_directory.starts_with(input)||input.starts_with(&self.work_directory){
                return Err(invalid("trusted node scratch must be separate from every selected input/credential/tool directory"));
            }
        }
        Ok(())
    }
}
fn credential_syntax(bytes:&[u8])->Result<()>{
    if bytes.is_empty()||bytes.len()>16_384||!bytes.is_ascii(){return Err(invalid("bounded private RPC user/password config required"));}
    let text=std::str::from_utf8(bytes).map_err(|_|invalid("private RPC config encoding"))?;
    let mut names=std::collections::BTreeSet::new();
    for line in text.lines(){
        let line=line.trim();if line.is_empty()||line.starts_with('#'){continue;}
        let(key,value)=line.split_once('=').ok_or_else(||invalid("private RPC config key/value required"))?;
        let key=key.trim();let value=value.trim();
        if !matches!(key,"rpcuser"|"rpcpassword")||!names.insert(key)
            ||value.is_empty()||value.len()>1024||value.chars().any(char::is_control){
            return Err(invalid("only one explicit RPC user and password are accepted; no includes, cookie paths, wallets or remote overrides"));
        }
    }
    if names.len()!=2{return Err(invalid("explicit RPC user and password are both required; no cookie fallback"));}
    Ok(())
}
fn credentials(request:&Request)->Result<()>{
    #[cfg(unix)]{
        use std::os::unix::fs::MetadataExt;
        let file=std::fs::symlink_metadata(&request.credentials.file).map_err(|_|invalid("private RPC credentials unavailable"))?;
        let parent=request.credentials.file.parent().ok_or_else(||invalid("RPC credential parent"))?;
        ensure_canonical_directory(parent)?;
        let dir=std::fs::symlink_metadata(parent).map_err(|_|invalid("private RPC directory unavailable"))?;
        let uid=nix::unistd::geteuid().as_raw();
        if !file.is_file()||file.file_type().is_symlink()||file.nlink()!=1||file.uid()!=uid
            ||file.mode()&0o077!=0||dir.uid()!=uid||dir.mode()&0o077!=0{
            return Err(invalid("RPC credentials require current-user owner-only single regular file and private directory"));
        }
    }
    let bytes=local::read_bytes_bounded(&request.credentials.file,16_384)?;
    if local::hash(&bytes)!=request.credentials.sha256{return Err(invalid("private RPC credentials changed"));}
    credential_syntax(&bytes)
}
fn hash_line(bytes:&[u8])->Result<String>{
    let text=std::str::from_utf8(bytes).map_err(|_|invalid("Bitcoin hash response encoding"))?.trim_end_matches('\n');
    require_sha256(text,"Bitcoin active-chain hash")?;Ok(text.into())
}
fn chain(bytes:&[u8])->Result<ChainObservation>{
    let value:Value=crate::provider::decode_json(bytes,"Bitcoin chain status")?;
    let number=|field:&str|value[field].as_u64().and_then(|v|u32::try_from(v).ok()).ok_or_else(||invalid("Bitcoin chain height missing"))?;
    let progress=value["verificationprogress"].as_f64().ok_or_else(||invalid("Bitcoin verification progress missing"))?;
    let best=value["bestblockhash"].as_str().ok_or_else(||invalid("Bitcoin tip identity missing"))?;
    let work=value["chainwork"].as_str().ok_or_else(||invalid("Bitcoin chain work missing"))?;
    require_sha256(best,"Bitcoin tip")?;require_sha256(work,"Bitcoin chain work")?;
    let blocks=number("blocks")?;let headers=number("headers")?;
    if value["chain"]!="main"||value["initialblockdownload"]!=false||headers<blocks
        ||!progress.is_finite()||!(0.999..=1.0).contains(&progress){
        return Err(invalid("selected Bitcoin node is not a synchronized mainnet authority"));
    }
    Ok(ChainObservation{blocks,headers,best_block_hash:best.into(),chain_work:work.into(),
        initial_block_download:false,verification_progress:progress})
}
fn raw_header(bytes:&[u8])->Result<Vec<u8>>{
    let text=std::str::from_utf8(bytes).map_err(|_|invalid("Bitcoin raw header encoding"))?.trim_end_matches('\n');
    if text.len()!=160||!text.bytes().all(|b|b.is_ascii_digit()||(b'a'..=b'f').contains(&b)){
        return Err(invalid("Bitcoin node raw header must be exactly80bytes of lower-case hex"));
    }
    (0..160).step_by(2).map(|i|u8::from_str_radix(&text[i..i+2],16).map_err(|_|invalid("Bitcoin raw header hex"))).collect()
}
fn binding(verified:&header::Report,before:&ChainObservation,after:&ChainObservation,verbose:&Value,raw:&[u8],minimum:u32)->Result<u32>{
    let selected=verified.header.as_ref().ok_or_else(||invalid("matched Bitcoin header missing"))?;
    if verified.header_binding!=header::HeaderBinding::MatchesSelectedHeader
        ||raw.len()!=80||local::hash(raw)!=selected.sha256
        ||verbose["hash"]!=selected.bitcoin_block_hash
        ||verbose["height"].as_u64()!=Some(u64::from(selected.selected_height))
        ||verbose["time"].as_u64()!=Some(u64::from(selected.header_time_unix_seconds))
        ||after.blocks<before.blocks {
        return Err(invalid("Bitcoin node/retained header/height/time join differs"));
    }
    let reported=verbose["confirmations"].as_u64().and_then(|v|u32::try_from(v).ok())
        .ok_or_else(||invalid("selected header is not confirmed in the active main chain"))?;
    let current=after.blocks.checked_sub(selected.selected_height).and_then(|v|v.checked_add(1))
        .ok_or_else(||invalid("selected Bitcoin height exceeds current tip"))?;
    let initial=before.blocks.checked_sub(selected.selected_height).and_then(|v|v.checked_add(1))
        .ok_or_else(||invalid("selected Bitcoin height exceeds initial tip"))?;
    let work=verbose["chainwork"].as_str().ok_or_else(||invalid("selected Bitcoin work missing"))?;
    require_sha256(work,"selected Bitcoin work")?;
    if reported<minimum||current<minimum||initial<minimum
        ||work>before.chain_work.as_str()||work>after.chain_work.as_str(){
        return Err(invalid("selected Bitcoin anchor lacks required observed confirmations/work"));
    }
    Ok(reported.min(current).min(initial))
}
/// Explicit effectful verifier. Never called by ordinary offline proof inspection.
/// Trust is in the selected local full node/client; no private media/digest/proof
/// is sent in RPC, only public block heights and hashes.
pub fn verify(request:&Request,token:&CancellationToken)->Result<Report>{
    let started=Instant::now();request.validate()?;cancelled(token)?;
    ensure_canonical_directory(&request.work_directory)?;credentials(request)?;
    let verified=header::verify_retained(&request.selected_header,token)?;
    if verified.header_binding!=header::HeaderBinding::MatchesSelectedHeader{
        return Err(invalid("OTS proof must match the exact selected header before any node access"));
    }
    let selected=verified.header.as_ref().ok_or_else(||invalid("matched header missing"))?;
    let tool=identity(&request.bitcoin_cli.executable,134_217_728)?;
    if tool.0!=request.bitcoin_cli.sha256{return Err(invalid("selected Bitcoin client changed"));}
    let scratch=tempfile::Builder::new().prefix(".ots-node-").tempdir_in(&request.work_directory)
        .map_err(|_|invalid("cannot reserve private Bitcoin client scratch"))?;
    let root=scratch.path().canonicalize().map_err(|_|invalid("Bitcoin scratch canonical path"))?;
    let guard=||{
        cancelled(token)?;
        if started.elapsed().as_millis()>=u128::from(request.timeout_milliseconds){return Err(invalid("trusted node shared deadline exhausted"));}
        credentials(request)?;
        if identity(&request.bitcoin_cli.executable,134_217_728)?!=tool{return Err(invalid("Bitcoin client changed during verification"));}
        Ok(())
    };
    let config=AudioInspectionConfiguration{schema:crate::audio_inspection::AUDIO_INSPECTION_CONFIGURATION_SCHEMA_V1.into(),
        ffmpeg:request.bitcoin_cli.clone(),ffprobe:request.bitcoin_cli.clone(),
        tool_timeout_milliseconds:request.timeout_milliseconds,maximum_tool_output_bytes:1_048_576};
    let captures=std::cell::RefCell::new(Vec::new());
    let call=|method:&str,parameters:&[OsString]|->Result<Vec<u8>>{
        guard()?;
        let remaining=request.timeout_milliseconds.checked_sub(u64::try_from(started.elapsed().as_millis()).unwrap_or(u64::MAX))
            .filter(|v|*v>0).ok_or_else(||invalid("Bitcoin remaining deadline exhausted"))?;
        let mut conf=OsString::from("-conf=");conf.push(request.credentials.file.as_os_str());
        let mut data=OsString::from("-datadir=");data.push(root.as_os_str());
        let mut args=vec![conf,data,"-rpcconnect=127.0.0.1".into(),
            format!("-rpcport={}",request.rpc_port).into(),
            format!("-rpcclienttimeout={}",remaining.div_ceil(1000)).into(),method.into()];
        args.extend_from_slice(parameters);
        let output=run_tool_isolated_with_limits_guarded(&request.bitcoin_cli,"bitcoin-cli",&args,&config,token,
            GroupPolicy::Own,Some(&root),remaining,1_048_576,&guard)
            .map_err(|e|e.map_tool(|_|invalid("fixed Bitcoin node query failed; private diagnostics withheld")))?;
        if !output.stderr.is_empty(){return Err(invalid("Bitcoin node query emitted diagnostics; evidence refused"));}
        guard()?;
        captures.borrow_mut().push(Capture{operation:method.into(),stdout_sha256:local::hash(&output.stdout),stdout_bytes:output.stdout.len()as u64});
        Ok(output.stdout)
    };
    let version=call("-version",&[])?;
    let version_line=std::str::from_utf8(&version).map_err(|_|invalid("Bitcoin client version encoding"))?.lines().next().unwrap_or("");
    if version_line!="Bitcoin Core RPC client version v28.0.0"{return Err(invalid("actual Bitcoin client version differs from Core28.0"));}
    if hash_line(&call("getblockhash",&["0".into()])?)?!=GENESIS{return Err(invalid("selected Bitcoin node genesis is not mainnet"));}
    let before=chain(&call("getblockchaininfo",&[])?)?;
    let height=selected.selected_height.to_string();
    let active=hash_line(&call("getblockhash",&[height.clone().into()])?)?;
    if active!=selected.bitcoin_block_hash{return Err(invalid("selected OTS header is not the node's active-chain block at that height"));}
    let raw=raw_header(&call("getblockheader",&[active.clone().into(),"false".into()])?)?;
    let verbose:Value=crate::provider::decode_json(&call("getblockheader",&[active.clone().into(),"true".into()])?,"Bitcoin verbose header")?;
    let after=chain(&call("getblockchaininfo",&[])?)?;
    if hash_line(&call("getblockhash",&[height.into()])?)?!=active{return Err(invalid("observed Bitcoin reorg invalidated selected anchor"));}
    let confirmations=binding(&verified,&before,&after,&verbose,&raw,request.required_confirmations)?;
    guard()?;
    if header::verify_retained(&request.selected_header,token)?!=verified{return Err(invalid("retained OTS proof/header changed during node verification"));}
    guard()?;
    Ok(Report{schema:"aniflow.ots-trusted-node-verification/v1".into(),
        confirmed_height:selected.selected_height,bitcoin_block_hash:active,
        confirmations,required_confirmations:request.required_confirmations,
        header_time_unix_seconds:selected.header_time_unix_seconds,
        client_sha256:tool.0,client_version_line:version_line.into(),adapter_reference_revision:SOURCE_REVISION.into(),
        trust_reference:request.trust_reference.clone(),header_verification:verified,chain_before:before,chain_after:after,
        chain_verification:"active mainnet membership/header/height/work/confirmations reobserved through operator-selected trusted local Bitcoin Core; consensus is delegated to that node".into(),
        timestamp_state:"OTS commitment anchored in selected trusted main chain; nTime is Bitcoin-recorded time, not an independently certified accurate UTC bound".into(),
        observed_at:chrono::Utc::now(),captures:captures.into_inner(),accurate_utc_established:false,
        creator_ownership_established:false,native_qualified:false,publication_authority:false})
}
#[cfg(test)]
mod tests{
    use super::*;
    #[test]
    fn rpc_credentials_cannot_enable_remote_include_cookie_or_wallet_paths(){
        credential_syntax(b"rpcuser=selected\nrpcpassword=synthetic-only\n").unwrap();
        for extra in ["includeconf=/private/other","rpcconnect=example.com","rpccookiefile=/private/cookie","rpcwallet=wallet","[test]","rpcpassword=duplicate"]{
            let value=format!("rpcuser=u\nrpcpassword=synthetic-only\n{extra}\n");
            assert!(credential_syntax(value.as_bytes()).is_err());
        }
    }
    #[test]
    fn fork_initial_sync_or_missing_work_is_not_a_trusted_chain_observation(){
        let mut v=serde_json::json!({"chain":"main","initialblockdownload":false,"blocks":100,
            "headers":100,"verificationprogress":1.0,"bestblockhash":"a".repeat(64),"chainwork":"b".repeat(64)});
        chain(&serde_json::to_vec(&v).unwrap()).unwrap();
        v["chain"]=serde_json::json!("regtest");assert!(chain(&serde_json::to_vec(&v).unwrap()).is_err());
        v["chain"]=serde_json::json!("main");v["initialblockdownload"]=serde_json::json!(true);
        assert!(chain(&serde_json::to_vec(&v).unwrap()).is_err());
    }
    #[test]
    fn active_hash_and_raw_header_responses_have_exact_bounded_wire_forms(){
        assert_eq!(hash_line(format!("{}\n","a".repeat(64)).as_bytes()).unwrap(),"a".repeat(64));
        assert!(hash_line(format!("{}\n{}","a".repeat(64),"b".repeat(64)).as_bytes()).is_err());
        assert_eq!(raw_header("00".repeat(80).as_bytes()).unwrap(),vec![0;80]);
        assert!(raw_header("00".repeat(81).as_bytes()).is_err());
    }
    #[test]
    fn node_confirmation_cannot_join_a_different_height_time_or_header(){
        let mut raw=vec![0_u8;80];raw[68]=1;
        let verified=header::Report{schema:header::REPORT_SCHEMA.into(),request_sha256:"a".repeat(64),
            receipt_sha256:"b".repeat(64),subject_sha256:"c".repeat(64),subject_byte_count:80,
            proof_sha256:"d".repeat(64),proof_byte_count:80,proof_structure:super::super::StructureState::Parsed,
            subject_binding:super::super::SubjectBinding::MatchesExpectedSha256,
            header:Some(header::HeaderObservation{sha256:local::hash(&raw),byte_count:80,
                bitcoin_block_hash:"e".repeat(64),selected_height:100,merkle_root_hex:"00".repeat(32),
                merkle_root_sha256:"f".repeat(64),header_time_unix_seconds:1}),
            header_binding:header::HeaderBinding::MatchesSelectedHeader,matched_paths:vec![],
            timestamp_state:"synthetic-only".into(),chain_verification:"synthetic-only".into(),
            ownership:"not_established".into(),producer_acceptance:"not_observed".into()};
        let node=ChainObservation{blocks:110,headers:110,best_block_hash:"a".repeat(64),
            chain_work:"f".repeat(64),initial_block_download:false,verification_progress:1.0};
        let mut verbose=serde_json::json!({"hash":"e".repeat(64),"height":100,"time":1,"confirmations":11,"chainwork":"b".repeat(64)});
        assert_eq!(binding(&verified,&node,&node,&verbose,&raw,6).unwrap(),11);
        verbose["confirmations"]=serde_json::json!(5);
        assert!(binding(&verified,&node,&node,&verbose,&raw,6).is_err());
        verbose["confirmations"]=serde_json::json!(11);verbose["height"]=serde_json::json!(101);
        assert!(binding(&verified,&node,&node,&verbose,&raw,6).is_err());
        verbose["height"]=serde_json::json!(100);verbose["time"]=serde_json::json!(2);
        assert!(binding(&verified,&node,&node,&verbose,&raw,6).is_err());
        verbose["time"]=serde_json::json!(1);raw[0]=1;
        assert!(binding(&verified,&node,&node,&verbose,&raw,6).is_err());
    }

}
