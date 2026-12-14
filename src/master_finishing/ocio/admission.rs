use super::*;
use serde_yaml::Value;

pub(super) fn configuration(bytes:&[u8])->Result<()> {
    if bytes.is_empty()||bytes.len()>65_536||!bytes.is_ascii()
        ||bytes.contains(&b'&')||bytes.contains(&b'*')||bytes.contains(&b'$'){
        return Err(invalid("OCIO requires bounded ASCII with no aliases, anchors or environment substitution"));
    }
    let value:Value=serde_yaml::from_slice(bytes)
        .map_err(|_|invalid("OCIO configuration YAML is invalid"))?;
    let root=value.as_mapping().ok_or_else(||invalid("OCIO configuration must be a mapping"))?;
    let key=|name:&str|Value::String(name.into());
    if !matches!(root.get(&key("ocio_profile_version")),Some(Value::Number(v)) if v.as_u64()==Some(2))
        ||root.get(&key("search_path")).is_some_and(|v|v.as_str()!=Some(""))
        ||root.get(&key("environment")).is_some_and(|v|v.as_mapping().is_none_or(|m|!m.is_empty()))
        ||root.get(&key("strictparsing")).is_some_and(|v|v.as_bool()!=Some(true))
        ||root.get(&key("colorspaces")).and_then(Value::as_sequence).is_none_or(|v|v.is_empty()||v.len()>64)
    {
        return Err(invalid("OCIO needs profile2, explicit local color spaces and no search path/environment"));
    }
    for name in root.keys(){
        let name=name.as_str().ok_or_else(||invalid("OCIO root key must be text"))?;
        if !["ocio_profile_version","search_path","environment","strictparsing","description",
            "roles","file_rules","displays","active_displays","active_views","colorspaces","luma"]
            .contains(&name){
            return Err(invalid("OCIO root property is outside the self-contained bake profile"));
        }
    }
    let mut nodes=0;
    visit(&value,0,&mut nodes)
}
fn visit(value:&Value,depth:usize,nodes:&mut usize)->Result<()> {
    *nodes+=1;
    if depth>32||*nodes>8192{return Err(invalid("OCIO configuration depth/node limit"));}
    match value{
        Value::Tagged(tagged)=>{
            let tag=tagged.tag.to_string();
            let name=tag.trim_start_matches('!').trim_start_matches('<').trim_end_matches('>');
            if !["ColorSpace","View","Rule","MatrixTransform","ExponentTransform","GroupTransform",
                "RangeTransform","LogTransform","LogAffineTransform","LogCameraTransform",
                "ExponentWithLinearTransform","FixedFunctionTransform","BuiltinTransform"].contains(&name){
                return Err(invalid("OCIO external/unknown transform tag is unsupported"));
            }
            visit(&tagged.value,depth+1,nodes)?;
        }
        Value::Mapping(map)=>for(k,v)in map{
            if k.as_str().is_none(){return Err(invalid("OCIO mapping keys must be text"));}
            visit(k,depth+1,nodes)?;visit(v,depth+1,nodes)?;
        },
        Value::Sequence(items)=>for item in items{visit(item,depth+1,nodes)?;},
        Value::Number(n)=>if n.as_f64().is_none_or(|v|!v.is_finite()){
            return Err(invalid("OCIO finite numeric configuration required"));
        },
        Value::String(s)=>if s.len()>4096||s.chars().any(|c|c.is_control()&&!matches!(c,'\n'|'\t')){
            return Err(invalid("OCIO bounded text required"));
        },
        _=>{},
    }
    Ok(())
}
#[cfg(test)]
mod tests{
    use super::*;
    const LOCAL:&str="ocio_profile_version: 2\nsearch_path: ''\nstrictparsing: true\ncolorspaces:\n  - !<ColorSpace> {name: source, to_scene_reference: !<MatrixTransform> {offset: [0, 0, 0, 0]}}\n";
    #[test]
    fn self_contained_native_color_data_does_not_allow_file_transform_or_context(){
        configuration(LOCAL.as_bytes()).unwrap();
        assert!(configuration(LOCAL.replace("MatrixTransform","FileTransform").as_bytes()).is_err());
        assert!(configuration(LOCAL.replace("name: source","name: $SOURCE").as_bytes()).is_err());
        assert!(configuration(LOCAL.replace("search_path: ''","search_path: /outside").as_bytes()).is_err());
    }
    #[test]
    fn aliases_unknown_tags_and_unbounded_values_are_refused(){
        assert!(configuration(LOCAL.replace("name: source","name: &alias source").as_bytes()).is_err());
        assert!(configuration(LOCAL.replace("MatrixTransform","NamedTransform").as_bytes()).is_err());
        assert!(configuration(LOCAL.replace("[0, 0, 0, 0]","[.nan, 0, 0, 0]").as_bytes()).is_err());
    }
}
