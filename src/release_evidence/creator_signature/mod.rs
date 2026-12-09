//! Exact public statement bytes plus independently verified detached RSA-PSS.
//! No private key, credential generation/import, C2PA or trusted identity owner.
mod types;
mod binding;
mod crypto;
mod native;
mod runtime;
pub use types::*;
pub use binding::{prepare,write_statement};
pub use crypto::verify;
pub use native::execute_invocation;
pub use runtime::{plan,run,resume,status};
use crate::destination::{cancelled,invalid,local};
use crate::frame_io::identity;
use crate::provider::{canonical_json_bytes,canonical_sha256,decode_json,require_sha256};
use crate::{CancellationToken,Result};
use std::collections::BTreeSet;
use std::path::{Component,Path,PathBuf};

pub const PROVIDER_ID:&str="org.egohygiene.aniflow.creator-signature-verification";
pub const CAPABILITY_ID:&str="aniflow/verify-creator-signature";
pub const ALGORITHM:&str="rsa3072-pss-sha256-mgf1sha256-salt32";
pub const STATEMENT_SCHEMA:&str="aniflow.creator-signature-statement/v1";
pub const REQUEST_SCHEMA:&str="aniflow.creator-signature-request/v1";
pub const OPERATION_SCHEMA:&str="aniflow.creator-signature-operation/v1";
pub const REPORT_SCHEMA:&str="aniflow.creator-signature-report/v1";
pub(crate) const DOCUMENT_BYTES:u64=65_536;
pub(crate) const REPORT_BYTES:u64=2_097_152;
pub(crate) const TOOL_BYTES:u64=536_870_912;
pub(crate) const SUBJECT_BYTES:u64=1_099_511_627_776;
pub(crate) const IDENTITY_SCOPE:&str="self_declared; key_fingerprint_is_authoritative_not_display_label";
pub(crate) const BYTE_SCOPE:&str="exact_current_public_subject_bytes; producer_acceptance_not_reobserved";
pub(crate) const RUNTIME_TRUST:&str="configured_openssl_executable_and_linked_libraries_are_trusted; fixed_empty_conf_and_module_directory; not_an_os_sandbox";
pub(crate) const OUTPUTS:[(&str,&str);4]=[
    ("signed_statement","artifacts/creator-signature/statement.json"),
    ("creator_certificate","artifacts/creator-signature/certificate.der"),
    ("detached_signature","artifacts/creator-signature/signature.bin"),
    ("signature_report","artifacts/creator-signature/private-verification.json"),
];
pub(crate) fn normalized(path:&Path)->bool {
    path.is_absolute() && path.to_str().is_some_and(|s|!s.chars().any(char::is_control)&&!s.split('/').any(|p|p=="."||p==".."))
        && !path.components().any(|c|matches!(c,Component::CurDir|Component::ParentDir))
}
fn label(s:&str)->bool { !s.trim().is_empty() && s.len()<=128 && !s.chars().any(char::is_control) }
fn id(s:&str)->bool { super::identifier(s) }
fn pin(s:&str)->Result<()> {require_sha256(s,"creator-signature SHA256")}
fn parse<T:serde::de::DeserializeOwned>(bytes:&[u8],what:&str)->Result<T> {
    if bytes.len() as u64>DOCUMENT_BYTES{return Err(invalid("creator-signature document exceeds 64 KiB"));}
    decode_json(bytes,what)
}
pub(crate) struct WorkControl<'a>{
    pub token:&'a CancellationToken,
    started:std::time::Instant,
    timeout:std::time::Duration,
}
impl<'a> WorkControl<'a>{
    pub(crate) fn new(request:&Request,token:&'a CancellationToken)->Self{Self::at(std::time::Instant::now(),request,token)}
    pub(crate) fn at(started:std::time::Instant,request:&Request,token:&'a CancellationToken)->Self{
        Self{token,started,timeout:std::time::Duration::from_millis(request.limits.overall_timeout_milliseconds)}
    }
    pub(crate) fn check(&self)->Result<()>{
        cancelled(self.token)?;
        if self.started.elapsed()>=self.timeout{return Err(invalid("overall public signature operation deadline exceeded"));}
        Ok(())
    }
    pub(crate) fn remaining_milliseconds(&self)->Result<u64>{
        self.check()?;Ok(self.timeout.saturating_sub(self.started.elapsed()).as_millis().max(1).min(u128::from(u64::MAX)) as u64)
    }
}
fn raw_object(value:&serde_json::Value)->Result<&serde_json::Map<String,serde_json::Value>>{
    value.as_object().ok_or_else(||invalid("creator signature records require object JSON forms"))
}
fn raw_request_shape(bytes:&[u8],prepare:bool)->Result<()>{
    let value:serde_json::Value=parse(bytes,"creator signature raw shape")?;let root=raw_object(&value)?;
    if prepare {
        if !root.get("subject_ids").is_some_and(|v|v.as_array().is_some_and(|a|a.iter().all(serde_json::Value::is_string))){
            return Err(invalid("signature subject_ids require an array of strings"));
        }
    }else{
        for name in ["openssl","limits","revocation"]{raw_object(root.get(name).ok_or_else(||invalid("signature request object missing"))?)?;}
        if !root.get("validity").is_some_and(serde_json::Value::is_string)
            ||!root["revocation"].get("kind").is_some_and(serde_json::Value::is_string){
            return Err(invalid("signature validity/revocation kinds require string JSON enum forms"));
        }
        let subjects=root.get("subjects").and_then(serde_json::Value::as_array).ok_or_else(||invalid("signature subjects need array JSON form"))?;
        for subject in subjects{let v=raw_object(subject)?;if !v.get("id").is_some_and(serde_json::Value::is_string)||!v.get("file").is_some_and(serde_json::Value::is_string){return Err(invalid("signature subject records require string ID/file fields"));}}
    }
    Ok(())
}
impl PrepareRequest {
    pub fn from_json_slice(bytes:&[u8])->Result<Self> {raw_request_shape(bytes,true)?;let v:Self=parse(bytes,"signature preparation request")?;v.validate()?;Ok(v)}
    pub fn validate(&self)->Result<()> {
        if self.schema!="aniflow.creator-signature-prepare-request/v1"||!normalized(&self.bundle_directory)
            ||self.subject_ids.is_empty()||self.subject_ids.len()>64||!label(&self.creator_label)
            ||self.subject_ids.iter().any(|s|!id(s))||self.subject_ids.iter().collect::<BTreeSet<_>>().len()!=self.subject_ids.len() {
            return Err(invalid("signature preparation needs a pinned archive and distinct explicit public subjects/creator label"));
        }
        for p in [&self.manifest_sha256,&self.certificate_sha256,&self.spki_sha256]{pin(p)?;}
        if canonical_json_bytes(self)?.len() as u64>DOCUMENT_BYTES{return Err(invalid("signature preparation exceeds 64 KiB"));}
        Ok(())
    }
}
impl Statement {
    pub fn from_json_slice(bytes:&[u8])->Result<Self> {
        let v:Self=parse(bytes,"exact public signature statement")?;v.validate()?;
        if canonical_json_bytes(&v)?!=bytes{return Err(invalid("sign the exact canonical statement bytes; whitespace/duplicate keys/alternate encodings refused"));}
        Ok(v)
    }
    pub fn validate(&self)->Result<()> {
        pin(&self.certificate_sha256)?;pin(&self.spki_sha256)?;
        if self.schema!=STATEMENT_SCHEMA||!id(&self.release_id)||!id(&self.version)||!label(&self.creator_label)
            ||self.creator_id!=format!("spki-sha256:{}",self.spki_sha256)||self.algorithm!=ALGORITHM
            ||self.identity_scope!=IDENTITY_SCOPE||self.subjects.is_empty()||self.subjects.len()>64 {
            return Err(invalid("unsupported exact public creator signature statement/profile"));
        }
        let mut seen=BTreeSet::new();
        for s in &self.subjects {
            pin(&s.sha256)?;
            if !id(&s.id)||seen.contains(&s.id)||s.byte_count==0||s.byte_count>SUBJECT_BYTES||s.parents.len()>8
                ||s.parents.iter().any(|p|!seen.contains(p))
                ||s.parents.iter().collect::<BTreeSet<_>>().len()!=s.parents.len() {
                return Err(invalid("signature subjects require distinct IDs, nonempty exact bytes and acyclic earlier public parents"));
            }
            seen.insert(s.id.clone());
        }
        if canonical_json_bytes(self)?.len() as u64>DOCUMENT_BYTES{return Err(invalid("signed public statement exceeds 64 KiB"));}
        Ok(())
    }
}
impl Denylist {
    pub fn from_json_slice(bytes:&[u8])->Result<Self>{let v:Self=parse(bytes,"local signature denylist")?;v.validate()?;if canonical_json_bytes(&v)?!=bytes{return Err(invalid("local denylist must use exact canonical bytes"));}Ok(v)}
    pub fn validate(&self)->Result<()> {
        if self.schema!="aniflow.creator-signature-denylist/v1"||!id(&self.policy_id)||self.issued_at>=self.expires_at{return Err(invalid("local denylist needs a bounded policy identity and ordered validity interval"));}
        for list in [&self.revoked_spki_sha256,&self.revoked_certificate_sha256] {
            if list.len()>256||list.iter().collect::<BTreeSet<_>>().len()!=list.len(){return Err(invalid("local denylist is excessive or duplicated"));}
            for p in list{pin(p)?;}
        }
        Ok(())
    }
}
impl Request {
    pub fn from_json_slice(bytes:&[u8])->Result<Self>{raw_request_shape(bytes,false)?;let v:Self=parse(bytes,"creator signature verification request")?;v.validate()?;Ok(v)}
    pub fn validate(&self)->Result<()> {
        if self.schema!=REQUEST_SCHEMA||!cfg!(unix)||self.subjects.is_empty()||self.subjects.len()>64
            ||!normalized(&self.provider_executable)||!normalized(&self.openssl.executable)||!normalized(&self.verification_work_directory) {
            return Err(invalid("public signature verification needs explicit Unix tools and bounded subject file bindings"));
        }
        let paths=[&self.statement_file,&self.certificate_file,&self.signature_file];
        if paths.iter().any(|p|!normalized(p)){return Err(invalid("signature inputs need normalized absolute paths"));}
        let version=semver::Version::parse(&self.openssl.version).map_err(|_|invalid("OpenSSL version must be exact semantic version"))?;
        if version.major!=3||!version.pre.is_empty()||!version.build.is_empty()
            ||!self.openssl_version_line.starts_with(&format!("OpenSSL {} ",self.openssl.version))
            ||self.openssl_version_line.len()>256||!self.openssl_version_line.is_ascii()
            ||self.openssl_version_line.chars().any(char::is_control) {
            return Err(invalid("only a pinned exact OpenSSL 3 release/version line is supported; LibreSSL and ambient discovery refused"));
        }
        for p in [&self.statement_sha256,&self.certificate_sha256,&self.signature_sha256,&self.spki_sha256,&self.openssl.sha256]{pin(p)?;}
        let mut ids=BTreeSet::new();
        let mut files=vec![self.statement_file.clone(),self.certificate_file.clone(),self.signature_file.clone()];
        for s in &self.subjects {
            if !id(&s.id)||!ids.insert(&s.id)||!normalized(&s.file){return Err(invalid("subject file IDs/locators must be distinct and normalized"));}
            files.push(s.file.clone());
        }
        if let RevocationPolicy::PinnedLocalDenylist{file,sha256}=&self.revocation {
            if !normalized(file){return Err(invalid("local denylist needs a normalized file"));}pin(sha256)?;files.push(file.clone());
        }
        files.push(self.openssl.executable.clone());files.push(self.provider_executable.clone());
        for (i,a) in files.iter().enumerate(){for b in &files[..i]{if a.starts_with(b)||b.starts_with(a){return Err(invalid("signature inputs/tools must be distinct nonoverlapping paths"));}}}
        protect(&self.verification_work_directory,&protected_roots(self)?)?;
        let l=&self.limits;
        if !(1..=SUBJECT_BYTES).contains(&l.maximum_subject_bytes)
            ||l.maximum_total_subject_bytes<l.maximum_subject_bytes||l.maximum_total_subject_bytes>SUBJECT_BYTES
            ||!(16_777_216..=SUBJECT_BYTES).contains(&l.maximum_working_bytes)||l.minimum_free_bytes>SUBJECT_BYTES
            ||!(1..=120_000).contains(&l.tool_timeout_milliseconds)
            ||!(1..=1_080_000).contains(&l.overall_timeout_milliseconds)
            ||canonical_json_bytes(self)?.len() as u64>DOCUMENT_BYTES {
            return Err(invalid("signature verification resource/request limits exceed the finite profile"));
        }
        Ok(())
    }
}
impl Operation {
    pub(crate) fn validate(&self)->Result<()> {
        self.request.validate()?;self.statement.validate()?;
        let r=&self.request;
        if self.schema!=OPERATION_SCHEMA||self.statement.certificate_sha256!=r.certificate_sha256
            ||self.statement.spki_sha256!=r.spki_sha256||self.statement.subjects.len()!=r.subjects.len()
            ||local::hash(&canonical_json_bytes(&self.statement)?)!=r.statement_sha256
            ||self.tool_byte_count==0||self.tool_byte_count>TOOL_BYTES {
            return Err(invalid("signature operation differs from its selected statement/key/certificate"));
        }
        let mut expected=vec![
            InputIdentity{id:"statement".into(),sha256:r.statement_sha256.clone(),byte_count:canonical_json_bytes(&self.statement)?.len() as u64},
            InputIdentity{id:"certificate".into(),sha256:r.certificate_sha256.clone(),byte_count:self.input("certificate")?.byte_count},
            InputIdentity{id:"signature".into(),sha256:r.signature_sha256.clone(),byte_count:384},
        ];
        let mut total=0u64;
        for (i,(s,f)) in self.statement.subjects.iter().zip(&r.subjects).enumerate(){
            if s.id!=f.id||s.byte_count>r.limits.maximum_subject_bytes{return Err(invalid("subject bindings must exactly follow signed statement order"));}
            total=total.checked_add(s.byte_count).ok_or_else(||invalid("signed subject allowance overflow"))?;
            expected.push(InputIdentity{id:format!("subject_{i:04}"),sha256:s.sha256.clone(),byte_count:s.byte_count});
        }
        if total>r.limits.maximum_total_subject_bytes{return Err(invalid("signed subjects exceed total byte allowance"));}
        if let RevocationPolicy::PinnedLocalDenylist{sha256,..}=&r.revocation {
            expected.push(InputIdentity{id:"denylist".into(),sha256:sha256.clone(),byte_count:self.input("denylist")?.byte_count});
        }
        if self.inputs!=expected||!(1..=DOCUMENT_BYTES).contains(&self.input("certificate")?.byte_count)
            ||self.inputs.iter().any(|p|p.id=="denylist"&&!(1..=DOCUMENT_BYTES).contains(&p.byte_count))
            ||canonical_json_bytes(self)?.len() as u64>REPORT_BYTES {
            return Err(invalid("signature operation input memberships or document bounds differ"));
        }
        self.working_bytes()?;
        Ok(())
    }
    pub(crate) fn input(&self,id:&str)->Result<&InputIdentity>{
        let v=self.inputs.iter().filter(|x|x.id==id).collect::<Vec<_>>();
        if v.len()!=1{return Err(invalid("signature operation input missing or ambiguous"));}Ok(v[0])
    }
    pub(crate) fn source_paths(&self)->Vec<(&str,&Path)> {
        let r=&self.request;
        let mut v=vec![("statement",r.statement_file.as_path()),("certificate",r.certificate_file.as_path()),("signature",r.signature_file.as_path())];
        for (i,s) in r.subjects.iter().enumerate(){v.push((self.inputs[3+i].id.as_str(),s.file.as_path()));}
        if let RevocationPolicy::PinnedLocalDenylist{file,..}=&r.revocation{v.push(("denylist",file.as_path()));}
        v
    }
    pub(crate) fn working_bytes(&self)->Result<u64>{
        let subjects=self.statement.subjects.iter().try_fold(0u64,|n,s|n.checked_add(s.byte_count).ok_or_else(||invalid("signature working allowance overflow")))?;
        let n=subjects.checked_mul(2).and_then(|n|n.checked_add(self.tool_byte_count.checked_mul(2)?))
            .and_then(|n|n.checked_add(REPORT_BYTES*6+DOCUMENT_BYTES*12+16_777_216)).ok_or_else(||invalid("signature working allowance overflow"))?;
        if n>self.request.limits.maximum_working_bytes{return Err(invalid("signature retained inputs, tools, scratch, reports and promoted output copies exceed working allowance"));}
        Ok(n)
    }
}
/// Root guards run before creating any output parent or private scratch.
pub(crate) fn protected_roots(request:&Request)->Result<Vec<PathBuf>>{
    let mut files=vec![request.statement_file.clone(),request.certificate_file.clone(),request.signature_file.clone(),
        request.openssl.executable.clone(),request.provider_executable.clone()];
    files.extend(request.subjects.iter().map(|s|s.file.clone()));
    if let RevocationPolicy::PinnedLocalDenylist{file,..}=&request.revocation{files.push(file.clone());}
    files.iter().map(|file|file.parent().map(Path::to_owned).ok_or_else(||invalid("signature input/tool root missing"))).collect()
}
pub(crate) fn check_roots(roots:&[PathBuf])->Result<()>{
    for root in roots{crate::frame_io::ensure_canonical_directory(root)?;}Ok(())
}
pub(crate) fn protect(target:&Path,roots:&[PathBuf])->Result<()>{
    if roots.iter().any(|root|target.starts_with(root)||root.starts_with(target)){
        return Err(invalid("verification outputs/work must be separate from every original input/tool directory tree"));
    }
    Ok(())
}
#[cfg(all(test,unix))]
mod tests;
