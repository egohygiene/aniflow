//! Separately requested encrypted setup; public projection is self-declared.
//! No plaintext key, passphrase value, discovery or automatic media-workflow setup.
use super::*;
use crate::audio_inspection::{AudioInspectionConfiguration,process::{GroupPolicy,run_openssl_isolated_guarded}};
use crate::frame_io::{ensure_canonical_directory,copy_pinned_with_reserve_guarded};
use serde::{Deserialize,Serialize};
use std::ffi::OsString;

#[derive(Deserialize)]
#[serde(tag="kind",rename_all="snake_case",deny_unknown_fields)]
pub enum Source{Generate,ImportEncrypted{key:signing::ExistingKey}}
/// Private caller input only. No Serialize/Debug implementations.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SetupRequest{
    pub schema:String,pub source:Source,pub passphrase:signing::ExistingKey,
    pub openssl:crate::audio_inspection::AudioToolPin,pub openssl_version_line:String,
    pub creator_label:String,pub certificate_days:u16,pub timeout_milliseconds:u64,
    pub maximum_working_bytes:u64,pub minimum_free_bytes:u64,
}
#[derive(Debug,Clone,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PublicRecord{
    pub schema:String,pub creator_id:String,pub creator_label:String,pub spki_sha256:String,
    pub certificate_sha256:String,pub certificate_byte_count:u64,
    pub not_before:chrono::DateTime<chrono::Utc>,pub not_after:chrono::DateTime<chrono::Utc>,
    pub encryption_profile:String,pub pbes2_salt_bytes:u64,pub openssl_sha256:String,
    pub openssl_version_line:String,pub identity_scope:String,pub certificate_chain:String,
    pub native_qualified:bool,pub publication_authority:bool,
}
#[derive(Debug,Clone,Serialize)]
pub struct SetupResult{
    pub schema:String,pub directory:PathBuf,pub public_record:PublicRecord,
    pub private_storage:String,pub next_action:String,
}
fn creator_label(value:&str)->bool{!value.trim().is_empty()&&value.len()<=64
    &&value.bytes().all(|b|b.is_ascii_alphanumeric()||b" ._-".contains(&b))}
impl SetupRequest{
    pub fn from_json_slice(bytes:&[u8])->Result<Self>{
        if bytes.len()>65_536{return Err(invalid("private credential setup request exceeds64KiB"));}
        let wire:serde_json::Value=decode_json(bytes,"private credential setup request")?;
        for p in ["","/source","/passphrase","/openssl"]{
            if !wire.pointer(p).is_some_and(serde_json::Value::is_object){return Err(invalid("credential setup object records required"));}
        }
        if wire["source"]["kind"]=="import_encrypted"&&!wire.pointer("/source/key").is_some_and(serde_json::Value::is_object){
            return Err(invalid("encrypted import key object required"));
        }
        let value:Self=decode_json(bytes,"private credential setup request")?;value.validate()?;Ok(value)
    }
    fn validate(&self)->Result<()>{
        pin(&self.passphrase.sha256)?;pin(&self.openssl.sha256)?;
        let version=semver::Version::parse(&self.openssl.version).map_err(|_|invalid("setup exact OpenSSL version required"))?;
        if self.schema!="aniflow.creator-credential-setup/v1"||!cfg!(unix)
            ||version.major!=3||!version.pre.is_empty()||!version.build.is_empty()
            ||!normalized(&self.openssl.executable)||!normalized(&self.passphrase.file)
            ||!self.openssl_version_line.starts_with(&format!("OpenSSL {} ",self.openssl.version))
            ||self.openssl_version_line.len()>256||!self.openssl_version_line.is_ascii()
            ||self.openssl_version_line.chars().any(char::is_control)
            ||!creator_label(&self.creator_label)||!(1..=365).contains(&self.certificate_days)
            ||!(1..=120_000).contains(&self.timeout_milliseconds)
            ||self.maximum_working_bytes<33_554_432||self.maximum_working_bytes>1_073_741_824
            ||self.minimum_free_bytes>SUBJECT_BYTES{
            return Err(invalid("separate setup requires explicit OpenSSL3/passphrase/self-declared label/lifetime and finite bounds"));
        }
        if let Source::ImportEncrypted{key}=&self.source{
            pin(&key.sha256)?;
            if !normalized(&key.file)||key.file==self.passphrase.file{return Err(invalid("distinct explicit encrypted import source required"));}
        }
        Ok(())
    }
}
fn args(values:&[&str])->Vec<OsString>{values.iter().map(OsString::from).collect()}
fn password(path:&Path)->OsString{let mut arg=OsString::from("file:");arg.push(path.as_os_str());arg}
fn encryption_metadata(bytes:&[u8])->Result<u64>{
    let text=std::str::from_utf8(bytes).map_err(|_|invalid("encrypted PKCS8 ASN1 metadata encoding"))?;
    for oid in ["PBES2","PBKDF2","hmacWithSHA256","aes-256-cbc"]{
        if text.lines().filter(|l|l.contains("OBJECT")&&l.rsplit(':').next().is_some_and(|v|v.trim()==oid)).count()!=1{
            return Err(invalid("encrypted PKCS8 does not use the selected PBES2/AES256/PBKDF2-HMACSHA256 profile"));
        }
    }
    let integers=text.lines().filter(|l|l.contains("INTEGER")).map(|l|
        u64::from_str_radix(l.rsplit(':').next().unwrap_or("").trim(),16)
            .map_err(|_|invalid("encrypted PKCS8 iteration metadata invalid"))).collect::<Result<Vec<_>>>()?;
    if integers!=vec![600_000]&&integers!=vec![600_000,32]{return Err(invalid("encrypted PKCS8 iteration count differs from600000"));}
    let salt=text.lines().find(|l|l.contains("OCTET STRING")).and_then(|l|l.rsplit(':').next())
        .ok_or_else(||invalid("encrypted PKCS8 salt metadata missing"))?.trim();
    if salt.len()<16||salt.len()>128||salt.len()%2!=0||!salt.bytes().all(|b|b.is_ascii_hexdigit()){
        return Err(invalid("encrypted PKCS8 salt outside inspected8..64byte profile"));
    }
    Ok(salt.len()as u64/2)
}
/// No operation occurs until this separately selected API/command is invoked.
pub fn setup(request:&SetupRequest,root:&Path,token:&CancellationToken)->Result<SetupResult>{
    request.validate()?;local::parent(root)?;
    let control=WorkControl{token,started:std::time::Instant::now(),
        timeout:std::time::Duration::from_millis(request.timeout_milliseconds)};
    control.check()?;
    signing::private_file_pin(&request.passphrase,&control)?;
    if binding::identity_controlled(&request.passphrase.file,1024,&control)?.1==0{
        return Err(invalid("setup passphrase file is empty or exceeds1024bytes"));
    }
    let tool=binding::identity_controlled(&request.openssl.executable,TOOL_BYTES,&control)?;
    if tool.0!=request.openssl.sha256{return Err(invalid("credential setup OpenSSL pin changed"));}
    let mut inputs=vec![&request.passphrase.file,&request.openssl.executable];
    if let Source::ImportEncrypted{key}=&request.source{signing::key_header(key,true,&control)?;inputs.push(&key.file);}
    if !normalized(root)||inputs.iter().any(|p|root.starts_with(p)||p.starts_with(root)){
        return Err(invalid("credential output overlaps selected original key/passphrase/tool"));
    }
    let required=tool.1.checked_mul(2).and_then(|n|n.checked_add(33_554_432))
        .ok_or_else(||invalid("credential setup work allowance overflow"))?;
    if required>request.maximum_working_bytes{return Err(invalid("credential setup exceeds selected finite work allowance"));}
    crate::video_assembly::require_storage(root.parent().ok_or_else(||invalid("credential output parent"))?,required,request.minimum_free_bytes)?;
    local::directory(root)?;
    let scratch=tempfile::Builder::new().prefix(".credential-work-").tempdir_in(root)
        .map_err(|_|invalid("cannot reserve private credential scratch"))?;
    let work=scratch.path().canonicalize().map_err(|_|invalid("credential scratch canonical path"))?;
    local::directory(&work.join(".openssl-modules"))?;
    let mature=std::cell::RefCell::new(Vec::<(PathBuf,(String,u64))>::new());
    let guard=||{
        control.check()?;signing::private_file_pin(&request.passphrase,&control)?;
        if binding::identity_controlled(&request.openssl.executable,TOOL_BYTES,&control)?!=tool{
            return Err(invalid("credential setup OpenSSL changed"));
        }
        if let Source::ImportEncrypted{key}=&request.source{signing::key_header(key,true,&control)?;}
        for(file,pin)in mature.borrow().iter(){
            if binding::identity_controlled(file,pin.1,&control)?!=*pin{return Err(invalid("credential setup private/public work input changed"));}
        }
        crate::video_assembly::require_storage(&work,0,request.minimum_free_bytes)
    };
    let config=AudioInspectionConfiguration{schema:crate::audio_inspection::AUDIO_INSPECTION_CONFIGURATION_SCHEMA_V1.into(),
        ffmpeg:request.openssl.clone(),ffprobe:request.openssl.clone(),
        tool_timeout_milliseconds:request.timeout_milliseconds,maximum_tool_output_bytes:DOCUMENT_BYTES};
    let call=|argv:Vec<OsString>,progress:bool|->Result<Vec<u8>>{
        let capture=run_openssl_isolated_guarded(&request.openssl,"openssl-credential-setup",&argv,&config,token,
            GroupPolicy::Own,&work,control.remaining_milliseconds()?,DOCUMENT_BYTES,&guard,&||control.check().is_err())
            .map_err(|e|e.map_tool(|_|invalid("credential setup native command failed; private diagnostics withheld")))?;
        if !progress&&!capture.stderr.is_empty(){return Err(invalid("credential setup diagnostics; private result refused"));}
        control.check()?;Ok(capture.stdout)
    };
    if call(args(&["version"]),false)?!=format!("{}\n",request.openssl_version_line).as_bytes(){
        return Err(invalid("actual credential setup OpenSSL version differs"));
    }
    match &request.source{
        Source::Generate=>{
            let mut argv=args(&["genpkey","-algorithm","RSA","-pkeyopt","rsa_keygen_bits:3072","-aes-256-cbc","-pass"]);
            argv.push(password(&request.passphrase.file));argv.extend(args(&["-out","bootstrap.pem"]));
            if !call(argv,true)?.is_empty(){return Err(invalid("unexpected private-key generation output; nothing retained publicly"));}
            #[cfg(unix)]{
                use std::os::unix::fs::PermissionsExt;
                std::fs::set_permissions(work.join("bootstrap.pem"),std::fs::Permissions::from_mode(0o600))
                    .map_err(|_|invalid("private bootstrap key mode unavailable"))?;
            }
        }
        Source::ImportEncrypted{key}=>{
            let pin=binding::identity_controlled(&key.file,16_384,&control)?;
            copy_pinned_with_reserve_guarded(&key.file,&work.join("bootstrap.pem"),&pin,16_384,token,request.minimum_free_bytes,&guard)?;
        }
    }
    let bootstrap=signing::ExistingKey{file:work.join("bootstrap.pem"),sha256:identity(&work.join("bootstrap.pem"),16_384)?.0};
    signing::key_header(&bootstrap,true,&control)?;
    mature.borrow_mut().push((bootstrap.file.clone(),identity(&bootstrap.file,16_384)?));
    let mut wrap=args(&["pkcs8","-topk8","-in","bootstrap.pem","-passin"]);wrap.push(password(&request.passphrase.file));
    wrap.extend(args(&["-passout"]));wrap.push(password(&request.passphrase.file));
    wrap.extend(args(&["-v2","aes-256-cbc","-v2prf","hmacWithSHA256","-iter","600000","-out","key.pem"]));
    if !call(wrap,false)?.is_empty(){return Err(invalid("unexpected encrypted key rewrap stdout"));}
    #[cfg(unix)]{
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(work.join("key.pem"),std::fs::Permissions::from_mode(0o600))
            .map_err(|_|invalid("private rewrapped key mode unavailable"))?;
    }
    let key=signing::ExistingKey{file:work.join("key.pem"),sha256:identity(&work.join("key.pem"),16_384)?.0};
    signing::key_header(&key,true,&control)?;
    mature.borrow_mut().push((key.file.clone(),identity(&key.file,16_384)?));
    let salt=encryption_metadata(&call(args(&["asn1parse","-in","key.pem","-inform","PEM"]),false)?)?;
    let mut check=args(&["pkey","-in","key.pem","-passin"]);check.push(password(&request.passphrase.file));
    check.extend(args(&["-check","-noout"]));
    if call(check,false)?!=b"Key is valid\n"{return Err(invalid("generated/imported private key mathematics did not pass the selected native check"));}
    let mut public=args(&["pkey","-in","key.pem","-passin"]);public.push(password(&request.passphrase.file));
    public.extend(args(&["-pubout","-outform","DER"]));let spki=call(public,false)?;
    if spki.is_empty()||spki.len()>8192{return Err(invalid("generated/imported public key outside profile"));}
    local::write(&work.join("public.der"),&spki)?;
    mature.borrow_mut().push((work.join("public.der"),(local::hash(&spki),spki.len()as u64)));
    let text=call(args(&["rsa","-pubin","-inform","DER","-in","public.der","-text","-noout"]),false)?;
    if !text.starts_with(b"Public-Key: (3072 bit)\n"){return Err(invalid("only RSA3072 credential setup is supported"));}
    let mut cert=args(&["req","-new","-x509","-key","key.pem","-passin"]);cert.push(password(&request.passphrase.file));
    cert.extend(args(&["-sha256","-days"]));cert.push(request.certificate_days.to_string().into());
    cert.push("-subj".into());cert.push(format!("/CN={}",request.creator_label).into());
    cert.extend(args(&["-addext","basicConstraints=critical,CA:FALSE","-addext","keyUsage=critical,digitalSignature",
        "-outform","DER","-out","certificate.der"]));
    if !call(cert,false)?.is_empty(){return Err(invalid("unexpected certificate setup stdout"));}
    let cert_der=binding::bytes_controlled(&work.join("certificate.der"),DOCUMENT_BYTES,&control)?;
    mature.borrow_mut().push((work.join("certificate.der"),(local::hash(&cert_der),cert_der.len()as u64)));
    if call(args(&["x509","-inform","DER","-in","certificate.der","-outform","DER"]),false)?!=cert_der{
        return Err(invalid("setup certificate is not one canonical DER value"));
    }
    let cert_pub=call(args(&["x509","-inform","DER","-in","certificate.der","-pubkey","-noout"]),false)?;
    local::write(&work.join("certificate-public.pem"),&cert_pub)?;
    mature.borrow_mut().push((work.join("certificate-public.pem"),(local::hash(&cert_pub),cert_pub.len()as u64)));
    if call(args(&["pkey","-pubin","-in","certificate-public.pem","-pubout","-outform","DER"]),false)?!=spki{
        return Err(invalid("setup certificate/public key mismatch"));
    }
    let dates=call(args(&["x509","-inform","DER","-in","certificate.der","-noout","-startdate","-enddate"]),false)?;
    let(before,after)=crypto::certificate_dates(&dates)?;
    if crypto::certificate_time(before,after,chrono::Utc::now())!=CertificateTime::Current{
        return Err(invalid("setup certificate is not current at the local clock"));
    }
    guard()?;
    let private_pin=identity(&key.file,16_384)?;
    copy_pinned_with_reserve_guarded(&key.file,&root.join("private-key.pem"),&private_pin,16_384,token,request.minimum_free_bytes,&guard)?;
    local::write(&root.join("public-key.der"),&spki)?;local::write(&root.join("certificate.der"),&cert_der)?;
    let record=PublicRecord{schema:"aniflow.creator-credential-public/v1".into(),
        creator_id:format!("spki-sha256:{}",local::hash(&spki)),creator_label:request.creator_label.clone(),
        spki_sha256:local::hash(&spki),certificate_sha256:local::hash(&cert_der),certificate_byte_count:cert_der.len()as u64,
        not_before:before,not_after:after,encryption_profile:"PBES2/AES256-CBC/PBKDF2-HMAC-SHA256/600000; salt length observed; encrypted file storage, no OS keystore".into(),
        pbes2_salt_bytes:salt,openssl_sha256:tool.0,openssl_version_line:request.openssl_version_line.clone(),
        identity_scope:IDENTITY_SCOPE.into(),certificate_chain:"self_signed_leaf_only; external_chain_and_creator_identity_not_validated".into(),
        native_qualified:false,publication_authority:false};
    local::write(&root.join("public-record.json"),&local::bytes(&record)?)?;
    guard()?;
    let stored=signing::ExistingKey{file:root.join("private-key.pem"),sha256:private_pin.0};
    signing::key_header(&stored,true,&control)?;
    local::entries(&work,&["bootstrap.pem","key.pem","public.der","certificate.der","certificate-public.pem"],&[".openssl-modules"],false)?;
    local::entries(&work.join(".openssl-modules"),&[],&[],false)?;
    scratch.close().map_err(|_|invalid("private encrypted scratch cleanup incomplete; credential set requires inspection"))?;
    local::entries(root,&["private-key.pem","public-key.der","certificate.der","public-record.json"],&[],false)?;
    control.check()?;
    for(name,expected)in [("public-key.der",(local::hash(&spki),spki.len()as u64)),
        ("certificate.der",(local::hash(&cert_der),cert_der.len()as u64)),
        ("public-record.json",(local::hash(&local::bytes(&record)?),local::bytes(&record)?.len()as u64))]{
        if identity(&root.join(name),DOCUMENT_BYTES)?!=expected{return Err(invalid("credential public projection changed before completion"));}
    }
    signing::key_header(&stored,true,&control)?;
    control.check()?;
    Ok(SetupResult{schema:"aniflow.creator-credential-setup-result/v1".into(),directory:root.into(),public_record:record,
        private_storage:"owner-only encrypted private-key.pem; whole credential directory stays private; passphrase file is not copied".into(),
        next_action:"retain protected backups; distribute only explicitly selected public record/certificate/SPKI; select exact current key/passphrase pins separately for sign-encrypted; identity and native qualification remain separate".into()})
}
#[cfg(test)]
mod tests{
    use super::*;
    #[test]
    fn public_label_cannot_inject_an_x509_subject_or_another_option(){
        assert!(creator_label("Ego Hygiene"));
        for v in ["","  ","/CN=other","creator+O=other","creator\nother","creator=other"]{assert!(!creator_label(v));}
    }
    #[test]
    fn encryption_profile_refuses_weaker_or_ambiguous_kdf_metadata(){
        let text=b"0:d=0 OBJECT :PBES2\n1:d=0 OBJECT :PBKDF2\n2:d=0 OCTET STRING [HEX DUMP]:0011223344556677\n3:d=0 INTEGER :0927C0\n4:d=0 OBJECT :hmacWithSHA256\n5:d=0 OBJECT :aes-256-cbc\n";
        assert_eq!(encryption_metadata(text).unwrap(),8);
        let weak=std::str::from_utf8(text).unwrap().replace("0927C0","0800");
        assert!(encryption_metadata(weak.as_bytes()).is_err());
        assert!(encryption_metadata(std::str::from_utf8(text).unwrap().replace("hmacWithSHA256","hmacWithSHA1").as_bytes()).is_err());
    }
}
