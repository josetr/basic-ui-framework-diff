import { root, useState } from '@lynx-js/react';
import { catalog, groups, money, product, tint } from './catalog.js';
import './style.css';

const batch = 10000;
const rowHeight = 76;
const buffer = 8;

function Market() {
  const [query, setQuery] = useState('');
  const [group, setGroup] = useState(0);
  const [review, setReview] = useState(false);
  const [cart, setCart] = useState<Record<number, number>>({});
  const [limit, setLimit] = useState(batch);
  const [offset, setOffset] = useState(0);
  const [height, setHeight] = useState(900);
  const [fieldKey, setFieldKey] = useState(0);
  const items = review ? Object.keys(cart).map(Number) : catalog(query, group, limit);
  const count = Object.values(cart).reduce((a,b) => a+b, 0);
  const total = Object.entries(cart).reduce((sum,[id,n]) => sum + product(+id)[3]*n, 0);
  const start = Math.max(0, offset - buffer);
  const end = Math.min(items.length, offset + Math.ceil(height/rowHeight) + buffer + 1);
  const visible = Array.from({length: Math.max(0,end-start)}, (_, i) => items.at(start+i));

  function reset() {
    setOffset(0);
    setLimit(batch);
  }

  function change(id: number, delta: number) {
    setCart(current => {
      const next = {...current};
      next[id] = (next[id] || 0) + delta;
      if (next[id] <= 0) delete next[id];
      return next;
    });
  }

  return <view className="market">
    <view className="header">
      <view className="title">
        <text className="heading">{review ? 'Your basket' : 'Market'}</text>
        <text className="brand">LYNX</text>
      </view>
      {!review && <view className="filters">
        <view className="search">
          <x-input key={fieldKey} className="input" placeholder="Search products or SKU"
            default-value={query} bindinput={e => { setQuery(e.detail.value); reset(); }} />
          <view className="clear" bindtap={() => {setQuery(''); setFieldKey(fieldKey+1); reset();}}>
            <text className="small">Clear</text>
          </view>
        </view>
        <view className="groups">
          {groups.map((label,i) => <view key={label} className={i===group?'tab active':'tab'}
            bindtap={() => {setGroup(i); reset();}}>
            <text className={i===group?'small':'small white'}>{label}</text>
          </view>)}
        </view>
      </view>}
    </view>
    <scroll-view key={JSON.stringify([review,group,query])} className="list" scroll-orientation="vertical"
      bindlayoutchange={e=>setHeight(e.detail.height)}
      bindscroll={e=>{
        const top = Math.max(0,Math.floor(e.detail.scrollTop / rowHeight));
        if (top!==offset) setOffset(top);
        if (!review && items.length===limit && top+40>=limit) setLimit(limit+batch);
      }}>
      {items.length===0 ? <view className="message">
        <text>{review?'Your basket is empty':'No products found'}</text>
      </view> : <view className="content" style={{height:items.length*rowHeight+'px'}}>
        <view style={{height:start*rowHeight+'px'}} />
        {visible.map(id=>{
          const [name,category,unit,price] = product(id);
          const qty = cart[id] || 0;
          return <view key={id} className={qty?'row selected':'row'}>
            <view className="details" bindtap={()=>change(id,1)}>
              <view className="badge" style={{backgroundColor:tint[category]}}>
                <text className="letters">{name.slice(0,2).toUpperCase()}</text>
              </view>
              <view className="info">
                <text text-maxline="1" className="name">{name}</text>
                <text text-maxline="1" className="sku">{'#'+String(id+1).padStart(6,'0')+'  ·  '+unit}</text>
              </view>
              <text className="small">{money(price)}</text>
            </view>
            {qty>0 && <view className="quantity">
              <view className="minus" bindtap={()=>change(id,-1)}><text className="symbol">-</text></view>
              <text>{qty}</text>
            </view>}
            <view className="plus" bindtap={()=>change(id,1)}><text className="symbol lime">+</text></view>
          </view>;
        })}
      </view>}
    </scroll-view>
    <view className="footer">
      {review && <view className="clear" bindtap={()=>{setCart({});reset();}}><text className="white">Empty</text></view>}
      <view className="basket" bindtap={()=>{setReview(!review);reset();}}>
        <text>{(review?'Back to products':'View basket')+'  ·  '+count}</text>
        <text>{money(total)}</text>
      </view>
    </view>
  </view>;
}

root.render(<Market/>);
