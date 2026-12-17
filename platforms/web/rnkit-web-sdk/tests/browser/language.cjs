// Each concrete Rust entry point must be exercised. Absence in this engine
// counts only if the native feature check fails and the Rust call reports it.
module.exports = async function exercise() {
  const names = new Set(), unavailable = new Set();
  let assertions = 0;
  function check(value, name) {
    assertions++;
    if (!value) throw new Error("Mismatch in " + name);
  }
  function call(name, ...args) {
    names.add(name);
    try {
      return window.bindings.builtin(name, ...args);
    } catch (e) {
      throw new Error(name + " threw " + String(e));
    }
  }
  function throws(name, ...args) {
    names.add(name);
    try { window.bindings.builtin(name, ...args) }
    catch (error) { check(error instanceof Error, name + " exception"); return; }
    throw new Error("Expected an exception in " + name);
  }
  function optional(present, name, ...args) {
    if (present) return call(name, ...args);
    unavailable.add(name);
    throws(name, ...args);
  }
  const same = (a, b, label) => check(Object.is(a, b),label);
  const sequence = (a, b, label) => check(JSON.stringify(Array.from(a))===JSON.stringify(Array.from(b)),label);

  same(call("global::infinity"), Infinity, "Infinity");
  same(call("global::nan"), NaN, "NaN");
  same(call("global::undefined"), undefined, "undefined");
  for (const input of ["42", "한글", null]) same(call("global::is_nan", input), isNaN(input), "global isNaN");
  throws("global::is_nan", 5n);
  for (const [name,key] of Object.entries({e:"E",ln2:"LN2",ln10:"LN10",log10_e:"LOG10E",log2_e:"LOG2E",sqrt2:"SQRT2",sqrt_1_2:"SQRT1_2"})) {
    same(call("math::"+name),Math[key],key);
  }
  const buffer=new ArrayBuffer(32), view=new DataView(buffer);
  for(const little of [false,true]){
    const signed=-9007199254740997n, unsigned=18446744073709551613n;
    call("data_view::set_big_int64",view,1,signed,little);
    call("data_view::set_big_uint64",view,17,unsigned,little);
    same(view.getBigInt64(1,little),signed,"DataView signed write");
    same(view.getBigUint64(17,little),unsigned,"DataView unsigned write");
    same(call("data_view::get_big_int64",view,1,!little),view.getBigInt64(1,!little),"DataView endianness");
    same(call("data_view::get_big_uint64",view,17,little),unsigned,"DataView unsigned read");
  }
  throws("data_view::get_big_int64",view,31,false);
  throws("data_view::set_big_uint64",view,32,1n,true);
  for(const key of ["abs","sign","min","max","pow","sqrt","cbrt"]){
    const many=key==="min"||key==="max";
    const values=many?[27n,9n]:key==="pow"?[2n,7n]:[64n];
    const answer=optional(typeof BigInt[key]==="function","big_int::"+key,...(many?[values]:values));
    if(BigInt[key])same(answer,BigInt[key](...values),"BigInt."+key);
  }
  const types=[
    ["array",Array],["array_buffer",ArrayBuffer],["shared_array_buffer",globalThis.SharedArrayBuffer],
    ["map",Map],["set",Set],["promise",Promise],["regexp",RegExp],["typed_array",Object.getPrototypeOf(Uint8Array)]
  ];
  for(const [name,ctor] of types){
    const value=optional(!!ctor,name+"::species");
    if(ctor)same(value,ctor[Symbol.species],name+" species");
  }
  same(call("array::unscopables",[]),Array.prototype[Symbol.unscopables],"unscopables");
  for(const [name,receiver] of [
    ["array",[1,2,3]],["map",new Map([[1,2],[3,4]])],["set",new Set([2,4])],
    ["string","A🍀한"],["typed_array",new Int32Array([-1,2])],
    ["segments",new Intl.Segmenter("ko").segment("가나")],
  ])sequence(call(name+"::iterator",receiver),receiver,name+" iterator");

  for (const [name,example,source] of [
    ["async_function",async function(){},"return n + 1"],
    ["generator_function",function*(){},"yield n + 1"],
    ["async_generator_function",async function*(){},"yield n + 1"]
  ]) {
    same(call(name+"::constructor_of",example),example.constructor,name);
    const made=call(name+"::construct",example,["n",source]);
    const value=await made(5);
    same(value.next?(await value.next()).value:value,6,name+" constructor");
  }
  throws("async_function::constructor_of",function(){});
  const date=new Date(2022,3,2);
  same(call("date::get_year",date),date.getYear(),"Date.getYear");
  same(call("date::set_year",date,97),date.getTime(),"Date.setYear");
  same(date.getFullYear(),1997,"legacy year");
  same(call("date::to_gmt_string",date),date.toGMTString(),"Date.toGMTString");
  same(call("date::to_primitive",date,"number"),+date,"Date primitive");

  const error=new Error("hello");
  for(const [key,field] of Object.entries({line_number:"lineNumber",column_number:"columnNumber",file_name:"fileName",stack:"stack"})){
    same(call("error::"+key,error),error[field],"Error."+field);
  }
  const stack={};
  optional(Error.captureStackTrace,"error::capture_stack_trace",stack);
  if(Error.captureStackTrace)check(typeof stack.stack==="string","captureStackTrace");
  for(const [name,ctor] of [["internal_error",globalThis.InternalError],["suspend_error",WebAssembly.SuspendError]]){
    const read=optional(ctor,name+"::constructor");
    const made=optional(ctor,name+"::construct",["test"]);
    if(ctor){same(read,ctor,name+" identity");check(made instanceof ctor,name+" instance")}
  }
  const strict=()=>1;
  for(const key of ["caller","arguments"]){
    let guarded=false;
    try{Reflect.get(strict,key)}catch{guarded=true}
    if(guarded)throws("function::"+key,strict);
    else same(call("function::"+key,strict),strict[key],key);
  }
  same(call("function::has_instance",Map,new Map()),true,"hasInstance");
  strict.displayName="map";
  same(call("function::display_name",strict),"map","display name");

  const obj={},prop=Symbol("link");
  let v=1;
  const getter=()=>v, setter=x=>{v=x};
  call("object::define_getter",obj,prop,getter);
  call("object::define_setter",obj,prop,setter);
  same(call("object::lookup_getter",obj,prop),getter,"lookup getter");
  same(call("object::lookup_setter",obj,prop),setter,"lookup setter");
  obj[prop]=4;
  same(obj[prop],4,"getter value");
  same(call("object::proto",obj),Object.prototype,"__proto__");

  const handler=call("proxy_handler::new"), seen=new Set();
  const traps=["apply","construct","defineProperty","deleteProperty","get","getOwnPropertyDescriptor","getPrototypeOf","has","isExtensible","ownKeys","preventExtensions","set","setPrototypeOf"];
  const snake=key=>key.replace(/[A-Z]/g,c=>"_"+c.toLowerCase());
  for(const trap of traps)call("proxy_handler::"+snake(trap),handler,(...args)=>{seen.add(trap);return Reflect[trap](...args)});
  const proxy=new Proxy(function(n){return n},handler);
  same(proxy(8),8,"call proxy");
  new proxy();
  proxy.x=2;Reflect.defineProperty(proxy,"x",{value:3});same(proxy.x,3,"proxy get");
  Reflect.has(proxy,"x");Reflect.getOwnPropertyDescriptor(proxy,"x");Reflect.ownKeys(proxy);
  delete proxy.x;Reflect.setPrototypeOf(proxy,Reflect.getPrototypeOf(proxy));Reflect.isExtensible(proxy);Reflect.preventExtensions(proxy);
  same(seen.size,traps.length,"proxy traps");
  throws("proxy_handler::get",Object.freeze({}),getter);

  const text="안녕! x&y";
  for (const key of ["anchor","big","blink","bold","fixed","fontcolor","fontsize","italics","link","small","strike","sub","sup"]){
    same(call("string::"+key,text,'a"b'),text[key]('a"b'),"String."+key);
  }
  const boxed=call("string::boxed",42);
  check(boxed instanceof String && String(boxed)==="42","String constructor");
  const symbol=call("symbol::create","바다");
  same(typeof symbol,"symbol","symbol");
  same(symbol.description,"바다","symbol description");
  same(call("symbol::to_primitive",symbol,"string"),symbol,"Symbol primitive");
  same(call("symbol::match_all"),Symbol.matchAll,"Symbol.matchAll");
  sequence(call("regexp::matches",/x/g,"xox"),["x","x"],"RegExp match");
  sequence([...call("regexp::match_all",/x/g,"xox")].map(m=>m.index),[0,2],"RegExp matchAll");
  sequence(call("regexp::split",/,/,"1,2,3",2),["1","2"],"RegExp split");
  same(call("regexp::replace",/x/g,"xox","oo"),"ooooo","RegExp replace");
  same(call("regexp::search",/o/g,"xox"),1,"RegExp search");
  const regex=/a/;
  optional(regex.compile,"regexp::compile",regex,"b","i");
  if(regex.compile)check(regex.test("B"),"RegExp.compile");

  const ctor=call("typed_array::constructor");
  same(ctor,Object.getPrototypeOf(Uint8Array),"TypedArray intrinsic");
  const typed=(name,...args)=>call("typed_array::"+name,...args);
  for(const T of [Uint8Array,Int16Array,Float64Array,BigUint64Array]){
    same(typed("bytes_per_element",T),T.BYTES_PER_ELEMENT,"typed bytes");
    same(typed("name",T),T.name,"typed name");
  }
  const a=Int16Array.of(1,4,2,4), two=v=>v*2, even=v=>v%2===0;
  sequence(typed("entries",a),a.entries(),"entries");
  sequence(typed("values",a),a.values(),"values");
  sequence(typed("keys",a),a.keys(),"keys");
  same(typed("every",a,even),false,"every");
  same(typed("some",a,even),true,"some");
  same(typed("find",a,even),4,"find");
  same(typed("find_index",a,even),1,"findIndex");
  sequence(typed("filter",a,even),[4,2,4],"filter");
  sequence(typed("map",a,two),[2,8,4,8],"map");
  sequence(typed("from",Int8Array,[1,3],two),[2,6],"from");
  sequence(typed("of",Uint16Array,[1,5]),[1,5],"of");
  same(typed("join",a,"+"),"1+4+2+4","join");
  same(typed("last_index_of",a,4),3,"last_index_of");
  same(typed("last_index_of",a,4,2),1,"index from");
  const acc=(prev,curr)=>prev*10+curr;
  same(typed("reduce",a,acc),1424,"reduce without initial");
  same(typed("reduce_right",a,acc,3),34241,"reduce right");
  same(typed("to_locale_string",a),a.toLocaleString(),"locale string");
  same(typed("to_string",a),a.toString(),"array string");
  sequence(typed("reverse",a),[4,2,4,1],"reverse");
  sequence(typed("sort",a),[1,2,4,4],"sort");
  throws("typed_array::reduce",new Uint8Array(0),acc);

  const iter=[1,2,3].values();
  same(call("iterator::iterator",iter),iter,"Iterator iterator");
  if(globalThis.Iterator){
    class TestIterator extends Iterator { next(){return {done:true}} }
    check(call("iterator::construct_subclass",TestIterator) instanceof TestIterator,"Iterator subclass");
  } else optional(false,"iterator::construct_subclass",Object);
  const ad=Symbol.asyncDispose;
  const d=Symbol.dispose;
  function* count(){yield 1}
  const generator=count();
  optional(d&&generator[d],"iterator::dispose",generator);
  if(d&&generator[d])same(generator.next().done,true,"iterator disposed");
  async function* steps(){yield 1}
  const stream=steps();
  same(call("async_iterator::async_iterator",stream),stream,"AsyncIterator");
  await optional(ad&&stream[ad],"async_iterator::async_dispose",stream);
  if(ad&&stream[ad])same((await stream.next()).done,true,"async iterator disposed");
  const stack1=globalThis.DisposableStack&&new DisposableStack();
  const stack2=globalThis.AsyncDisposableStack&&new AsyncDisposableStack();
  optional(stack1,"disposable_stack::dispose",stack1||{});
  await optional(stack2,"async_disposable_stack::async_dispose",stack2||{});
  if(stack1)check(stack1.disposed,"DisposableStack");
  if(stack2)check(stack2.disposed,"AsyncDisposableStack");

  for(const key of ["windows","chunks","includes","join"]){
    const arg=key==="join"?" · ":2;
    const got=optional(typeof iter[key]==="function","iterator::"+key,[1,2,3].values(),arg);
    if(iter[key]){
      const expected=[1,2,3].values()[key](arg);
      if(key==="windows"||key==="chunks")sequence(got,expected,key);
      else same(got,expected,key);
    }
  }
  for(const key of ["zip","zipKeyed"]){
    const input=key==="zip"?[[1,2],[3,4]]:{a:[1,2],b:[3,4]};
    const got=optional(globalThis.Iterator?.[key],"iterator::"+snake(key),input);
    if(got)sequence(got,Iterator[key](input),key);
  }
  for(const key of ["allKeyed","allSettledKeyed"]){
    const input={a:1,b:Promise.resolve(2)};
    const got=await optional(Promise[key],"promise::"+snake(key),input);
    if(got)same(JSON.stringify(got),JSON.stringify(await Promise[key](input)),key);
  }
  return {names:[...names].sort(),unavailable:[...unavailable].sort(),assertions};
};