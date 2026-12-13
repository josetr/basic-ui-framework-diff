import { computed, List, type ListRef, mount, signal, Text, View } from "nsh";
import { Input } from "nsh/base";

const ink = "#143c34", lime = "#d4fa85";
const groups = ["All", "Fruit", "Bakery", "Drinks", "Dairy"];
const tint = ["white", "#ffdac7", "#ffebae", "#cde6ff", "#dfd7fa"];
const products: [string, number, string, number][] = [
  ["Blood orange", 1, "1 kg", 329],
  ["Sourdough", 2, "500 g", 450],
  ["Cold brew", 3, "330 ml", 375],
  ["Greek yogurt", 4, "250 g", 195],
  ["Pink Lady apple", 1, "1 kg", 285],
  ["Butter croissant", 2, "1 pc", 210],
  ["Sparkling water", 3, "1 L", 125],
  ["Fresh milk", 4, "1 L", 189],
  ["Blueberries", 1, "125 g", 395],
  ["Sesame bagel", 2, "1 pc", 185],
  ["Apple juice", 3, "750 ml", 345],
  ["Salted butter", 4, "250 g", 399],
  ["Banana", 1, "1 kg", 175],
  ["Rye bread", 2, "400 g", 295],
  ["Iced tea", 3, "330 ml", 275],
  ["Cheddar", 4, "200 g", 415],
  ["Strawberries", 1, "250 g", 395],
  ["Lemon cake", 2, "1 slice", 325],
  ["Ginger beer", 3, "330 ml", 280],
  ["Mozzarella", 4, "125 g", 240],
];
const product = (id: number) => products[id % products.length];
const money = (cents: number) => "$" + (cents / 100).toFixed(2);
const row = { flexDirection: "row", alignItems: "center" } as const;
const center = { alignItems: "center", justifyContent: "center" } as const;
const circle = { ...center, width: 44, height: 44, borderRadius: 22 };
const batch = 10000;

function App() {
  const query = signal(""), group = signal(0), reviewing = signal(false);
  const cart = signal(new Map<number, number>());
  const count = computed(() => [...cart().values()].reduce((a,b) => a+b,0));
  const total = computed(() => [...cart()].reduce((a,[id,n]) => a+product(id)[3]*n,0));
  const length = signal(batch);
  let list!: ListRef;
  function reset() {
    length.set(batch);
    list.scrollToOffset({offset: 0});
  }
  function change(id: number, delta: number) {
    const next = new Map(cart());
    const n = (next.get(id) || 0) + delta;
    if (n > 0) next.set(id,n);
    else next.delete(id);
    cart.set(next);
  }
  const items = computed(() => {
    if (reviewing()) return [...cart().keys()].sort((a,b)=>a-b);
    const q = query().trim().toLowerCase();
    const inGroup = (id: number) => !group() || product(id)[1] === group();
    if (/^#?\d+$/.test(q)) {
      const id = Number(q.replace("#","")) - 1;
      return id >= 0 && id < 4294967295 && inGroup(id) ? [id] : [];
    }
    const ids = products.map((_,i)=>i).filter(i=>inGroup(i) && product(i)[0].toLowerCase().includes(q));
    if (!ids.length) return [];
    return Array.from({length: length()},(_,i)=>ids[i%ids.length]+Math.floor(i/ids.length)*products.length);
  });
  return (
    <View style={{flex:1, backgroundColor:"#ffffff"}}>
      <View style={{padding:16,gap:12,backgroundColor:ink}}>
        <View style={{...row,height:32,justifyContent:"space-between"}}>
          <Text style={{color:"#ffffff",fontSize:20}}>{reviewing() ? "Your basket" : "Market"}</Text>
          <Text style={{color:lime,fontSize:12}}>NSH</Text>
        </View>
        {!reviewing() && <View style={{gap:12}}>
          <View style={{...row,height:48,backgroundColor:"#ffffff",borderRadius:8,paddingHorizontal:12}}>
            <Input style={{flex:1,height:44,fontSize:16,color:ink,backgroundColor:"#ffffff"}} value={query()}
              placeholder="Search products or SKU" autoCapitalize="none"
              onChange={({value})=>{query.set(value);reset()}} />
            <Text style={{color:ink,fontSize:14,padding:8}} onPress={()=>{query.set("");reset()}}>Clear</Text>
          </View>
          <View style={{...row,gap:4}}>
            {groups.map((label,i)=><View role="button" onPress={()=>{group.set(i);reset()}}
              style={{...center,flex:1,height:40,borderRadius:8,backgroundColor:group()===i?lime:"#275248"}}>
              <Text style={{fontSize:14,color:group()===i?ink:"#ffffff"}}>{label}</Text>
            </View>)}
          </View>
        </View>}
      </View>
      <List ref={list} each={items()} style={{flex:1}} estimatedItemSize={76}
        onLoadMore={()=>{if (!reviewing() && items().length>=batch) length.update(n=>n+batch)}}
        empty={<Text style={{padding:24,color:ink}}>{reviewing()?"Your basket is empty":"No products found"}</Text>}>
        {(id)=>{
          const p = ()=>product(id());
          const qty = ()=>cart().get(id()) || 0;
          const add = ()=>change(id(),1);
          return <View style={{...row,height:76,gap:12,paddingHorizontal:16,borderBottomWidth:1,borderBottomColor:"#e4ebe6",backgroundColor:qty()?"#f3faeb":"#ffffff"}}>
            <View onPress={add} activeStyle={{opacity:0.6}} style={{...row,flex:1,height:75,gap:12}}>
              <View style={{...center,width:42,height:42,borderRadius:8,backgroundColor:tint[p()[1]]}}>
                <Text style={{fontSize:18,color:ink}}>{p()[0].slice(0,2).toUpperCase()}</Text>
              </View>
              <View style={{flex:1,gap:4}}>
                <Text style={{numberOfLines:1,color:ink,fontSize:16}}>{p()[0]}</Text>
                <Text style={{numberOfLines:1,color:"#60766f",fontSize:12}}>{"#"+String(id()+1).padStart(6,"0")+"  ·  "+p()[2]}</Text>
              </View>
              <Text style={{color:ink,fontSize:14}}>{money(p()[3])}</Text>
            </View>
            {qty()>0 && <View style={{...row,gap:12}}>
              <View role="button" onPress={()=>change(id(),-1)} style={{...circle,backgroundColor:"#e0ece3"}}>
                <Text style={{color:ink,fontSize:20}}>-</Text>
              </View>
              <Text style={{color:ink}}>{qty()}</Text>
            </View>}
            <View role="button" onPress={add} activeStyle={{opacity:0.7}} style={{...circle,backgroundColor:ink}}>
              <Text style={{color:lime,fontSize:20}}>+</Text>
            </View>
          </View>
        }}
      </List>
      <View style={{...row,padding:12,gap:8,backgroundColor:ink}}>
        {reviewing() && <Text style={{color:"#ffffff",padding:8}} onPress={()=>cart.set(new Map())}>Empty</Text>}
        <View role="button" style={{...row,flex:1,height:52,backgroundColor:lime,borderRadius:8,paddingHorizontal:16,justifyContent:"space-between"}}
          onPress={()=>{reviewing.set(!reviewing());reset()}}>
          <Text style={{color:ink,fontSize:16}}>{(reviewing()?"Back to products":"View basket")+"  ·  "+count()}</Text>
          <Text style={{color:ink,fontSize:16}}>{money(total())}</Text>
        </View>
      </View>
    </View>
  );
}

mount(App);
