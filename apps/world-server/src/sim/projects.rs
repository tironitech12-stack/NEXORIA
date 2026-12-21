use super::*;

#[derive(Default,Serialize,Deserialize,Debug)]
#[serde(default)]
pub struct Enterprise{
 pub goal:usize,pub sites:Vec<usize>,pub source:String,pub sales:u32,pub purchases:u32,
 pub offers:u8,pub ledger:VecDeque<String>,pub plot:Option<usize>,pub order:Option<usize>,pub last_deal:usize,
 pub neighbor:bool,pub intention:String
}
#[derive(Serialize)]
pub struct Plan{pub title:&'static str,pub boards:u32,pub logs:u8,pub fiber:u8,pub handles:u32,pub tools:usize,pub time:u8}
const fn plan(title:&'static str,boards:u32,logs:u8,fiber:u8,handles:u32,tools:usize,time:u8)->Plan{
 Plan{title,boards,logs,fiber,handles,tools,time}
}
pub const PLANS:[Plan;5]=[
 plan("Casa de madeira",20,8,10,0,2,58),
 plan("Bancada",6,0,0,2,2,18),
 plan("Depósito",12,6,0,0,2,34),
 plan("Serraria manual",20,10,0,0,4,50),
 plan("Loja de madeira",30,12,8,0,4,64)
];
impl Person{
 pub fn boards(&self)->u32{self.goods.get("Tábua").copied().unwrap_or(0)}
 fn handles(&self)->u32{self.goods.get("Cabo").copied().unwrap_or(0)}
 fn stage(&self)->usize{self.business.sites.len()}
 pub fn propose(&mut self,goal:usize,source:&str,t:usize)->bool{
 if self.hp<=0 || goal<=self.stage() || goal<=self.business.goal || goal>5{return false}
 if goal>1 && self.life.identity.points[5]+self.life.identity.points[8]==0 && self.life.identity.value!=2{return false}
 self.business.goal=goal;self.business.source=source.into();
 self.note(t,&format!("Projeto de vida · {} ({source}).",PLANS[goal-1].title));true
 }
 pub fn project_chat(&mut self,s:&str,t:usize)->Option<String>{
 let goal=if ["comércio","comercio","madeireira","loja","comerciante","vender"].iter().any(|v|s.contains(v)){5}
 else if s.contains("serraria"){4}else if s.contains("depósito")||s.contains("deposito"){3}else if s.contains("bancada"){2}else if s.contains("casa"){1}else{return None};
 let recipe=&PLANS[goal-1];
 if self.stage()>=goal{return Some(format!("Já terminei a construção de {}. Tenho {} vendas registradas.",recipe.title,self.business.sales))}
 let inquiry=["quanto","quantas","quantos","custo","precisa","necessário","necessario"].iter().any(|v|s.contains(v));
 if !inquiry{self.propose(goal,"Conversa",t);}
 let intent=if self.business.goal>=goal{"Está nos meus planos."}else if inquiry{"Posso considerar esse projeto."}else{"Prefiro não assumir esse projeto agora."};
 Some(format!("{intent} {} exige {} tábuas, {} toras, {} fibras e {} cabos. Primeiro preciso concluir {}.",recipe.title,recipe.boards,recipe.logs,recipe.fiber,recipe.handles,PLANS[self.stage()].title))
 }
 fn load_wood(&mut self,m:&[u8],boards:u32,logs:u8)->bool{
 if self.boards()<boards && self.bag[1]>0{
 self.start("Desdobrando tora",if self.stage()>=4{5}else{12});true
 }else if self.boards()<boards||self.bag[1]<logs{self.seek(m,3,"Buscando madeira","Coletando",4);true}else{false}
 }
 pub(super) fn plan_work(&mut self,t:usize,m:&[u8])->bool{
 let stage=self.stage();
 if !self.floor || !self.axe || !self.knife || !self.skill{return false}
 let Some(home)=self.home else{return false};
 if stage==5{
 let store=self.business.sites[4];
 if self.business.offers<3 {
 if self.load_wood(m,4,0){return true}
 if self.pos==store{self.start("Abastecendo loja",7);return true}
 }else if t%120>=80{return false}
 if let Some(q)=route(self.pos,m,|q|q==store){
 if q==self.pos{self.start("Atendendo na loja",8)}else{self.pos=q;self.action="Indo à loja".into()}
 return true
 }
 return false
 }
 if stage>=self.business.goal{return false}
 let spec=&PLANS[stage];
 if self.tools.len()+2<spec.tools{return false}
 if self.handles()<spec.handles && self.boards()>0 {self.start("Talhando cabos",if stage>=2{4}else{8});return true}
 if self.load_wood(m,spec.boards,spec.logs){return true}
 if self.bag[2]<spec.fiber{self.seek(m,5,"Buscando fibras","Coletando",3);return true}
 if stage==0{self.business.plot=Some(home)}
 else if self.business.plot.is_none_or(|p|m[p]!=0){
 self.business.plot=(0..4096).filter(|&q|m[q]==0 && (3..=10).contains(&distance(q,home)) && self.business.sites.iter().all(|&r|distance(q,r)>=3))
 .min_by_key(|&q|distance(q,home)*10+distance(q,self.pos));
 }
 if let Some(site)=self.business.plot && let Some(q)=route(self.pos,m,|q|q==site){
 if self.pos==site{self.start(&format!("Construindo · {}",spec.title),spec.time)}
 else{self.pos=q;self.action=format!("Levando materiais · {}",spec.title)}
 true
 }else{self.business.plot=None;false}
 }
 pub(super) fn finish_site(&mut self,m:&mut[u8])->String{
 let stage=self.stage();
 let Some(spec)=PLANS.get(stage) else{return "Projeto já encerrado.".into()};
 if self.business.goal<=stage || self.business.plot!=Some(self.pos) || self.action!=format!("Construindo · {}",spec.title) ||
 !self.floor || !self.skill || !self.axe || !self.knife || self.tools.len()+2<spec.tools ||
 (stage==0 && (m[self.pos]!=6 || self.home!=Some(self.pos))) || (stage>0 && m[self.pos]!=0) ||
 self.boards()<spec.boards || self.bag[1]<spec.logs || self.bag[2]<spec.fiber || self.handles()<spec.handles{
 self.business.plot=None;return "Obra adiada · terreno ou materiais indisponíveis.".into()
 }
 *self.goods.entry("Tábua".into()).or_default()-=spec.boards;
 *self.goods.entry("Cabo".into()).or_default()-=spec.handles;
 self.bag[1]-=spec.logs;self.bag[2]-=spec.fiber;
 m[self.pos]=9+stage as u8;
 self.business.sites.push(self.pos);self.business.plot=None;
 self.life.practice("Instalando assoalho",true);
 format!("Obra concluída · {}. Usei {} tábuas, {} toras, {} fibras e {} cabos.",spec.title,spec.boards,spec.logs,spec.fiber,spec.handles)
 }
 pub(super) fn buy(&mut self,t:usize,m:&[u8])->bool{
 if self.stage()==5 || self.boards()>=4 || self.bag[0]==0 || self.hunger>=40 || t<self.business.last_deal+90{return false}
 let Some(shop)=self.business.order else{return false};
 if let Some(q)=route(self.pos,m,|q|distance(q,shop)<=1){
 if q==self.pos{self.start("Negociando tábuas",5)}else{self.pos=q;self.action="Visitando a madeireira".into()}
 return true
 }false
 }
}
pub(super) fn sale(seller:&mut Person,buyer:&mut Person,t:usize){
 if seller.business.offers==0 || seller.hp<=0 || buyer.hp<=0 || seller.business.sites.get(4)!=Some(&seller.pos)
 || buyer.business.order!=Some(seller.pos) || distance(seller.pos,buyer.pos)>1 || buyer.action!="Negociando tábuas" || buyer.wait>0
 || buyer.bag[0]==0 || buyer.hunger>=45 || seller.bag[0]>=15 || buyer.boards()>=4 || t<buyer.business.last_deal+90{return}
 buyer.bag[0]-=1;seller.bag[0]+=1;seller.business.offers-=1;
 *buyer.goods.entry("Tábua".into()).or_default()+=1;
 seller.business.sales+=1;buyer.business.purchases+=1;buyer.business.last_deal=t;buyer.business.order=None;
 let line=format!("D{} · {} → {} · 1 tábua por 1 fruta",1+t/1440,seller.name,buyer.name);
 for a in [seller,buyer]{a.business.ledger.push_front(line.clone());a.business.ledger.truncate(30);a.note(t,&line)}
}
