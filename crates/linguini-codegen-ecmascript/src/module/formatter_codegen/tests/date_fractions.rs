use super::*;

#[test]
fn short_fraction_padding_uses_static_zeros_and_preserves_custom_getters() {
    let dates = linguini_cldr::compiled_date_formatting("en").unwrap();
    let mut script = String::from("import assert from 'node:assert/strict';\n");
    script.push_str(&date_formatter_helpers(true));
    for width in 1..=16 {
        let name = format!("fraction{width}");
        let pattern = "S".repeat(width);
        let compiled = date_parts(&pattern, &dates, &name, dates.locale);
        script.push_str(&crate::templates::render(
            "formatters/date",
            minijinja::context! { name, exported => false, parts => compiled.parts, tables => compiled.tables, periods => compiled.periods, clock => compiled.clock, digits => dates.digits, localize_result => compiled.localize_result },
        ));
        script.push_str(&format!(
            r#"{{
 const date=new Date(0), original=String.prototype.padEnd;
 const values=Array.from({{length:1000}},(_,index)=>index).concat([-12345678,-1,1.5,NaN,Infinity,'1','abcdef',null,undefined]);
 for(const value of values){{
  const text=String(value).padStart(3,'0'),expected={width}===3?text:text.padEnd({width},'0').slice(0,{width});
  let reads=0,padding=0;date.getUTCMilliseconds=()=>{{reads++;return value}};
  String.prototype.padEnd=function(...args){{padding++;return original.apply(this,args)}};
  let actual;try{{actual={name}(date)}}finally{{String.prototype.padEnd=original}}
  assert.equal(actual,expected,`width {width}, value ${{String(value)}}`);
  assert.equal(reads,1);assert.equal(padding,{padding_calls});
 }}
 let reads=0,conversions=0;date.getUTCMilliseconds=()=>{{reads++;return {{toString(){{conversions++;return '12345678901234567890'}}}}}};
 assert.equal({name}(date),{width}===3?'12345678901234567890':'12345678901234567890'.slice(0,{width}));
 assert.equal(reads,1);assert.equal(conversions,1);
 const failure=new Error('caller fraction');
 for(const getter of [()=>{{throw failure}},()=>({{toString(){{throw failure}}}})]){{
  date.getUTCMilliseconds=getter;
  assert.throws(()=>{name}(date),error=>error===failure);
 }}
}}
"#,
            padding_calls = usize::from(width > 12)
        ));
    }
    script.push_str("console.log('ok');\n");
    assert_eq!(execute(&script), "ok");
}
