//! The DATA rail's Reputation and Stats destinations use the existing General model.
//! No separate reputation or statistics store and no gameplay changes.
use super::*;
use super::super::data::unfiltered_data::{Destination,RAIL,RECORDS,DETAIL,rail,panel,label};
const FIRST:f32=91.0;
const PITCH:f32=47.0;
const ROWS:usize=10;

fn field(p:&mut ChildSpawnerCommands,c:&mut Ctx,name:&str,value:&str,y:f32) {
    label(p,c,name,Rect::new(DETAIL.min.x+9.0,y,DETAIL.min.x+196.0,y+27.0),Align::Left,amber(175.0));
    label(p,c,value,Rect::new(DETAIL.min.x+200.0,y,DETAIL.max.x-9.0,y+27.0),Align::Right,c.bright());
}
fn pager(p:&mut ChildSpawnerCommands,c:&mut Ctx,v:&StatsView,len:usize) {
    if len==0 { return; }
    let top=v.top[4];
    let count=format!("{}–{} / {}",top+1,(top+ROWS).min(len),len);
    label(p,c,&count,Rect::new(223.0,568.0,427.0,593.0),Align::Centre,c.bright());
    for (name,x,sp) in [("Up",190.0,Spot::ListUp),("Dn",431.0,Spot::ListDown)] {
        let r=Rect::new(x,568.0,x+28.0,593.0);
        c.boxed(p,r,amber(LINE),None);
        label(p,c,name,r,Align::Centre,c.bright());
        spot(p,r,sp);
    }
}
pub(super) fn draw(p:&mut ChildSpawnerCommands,c:&mut Ctx,v:&mut StatsView,s:&Snapshot) {
    if s.hide_reputation && v.reputation { v.switch(); }
    let reputation=v.reputation;
    let rows=s.rows(4,reputation);
    v.set_scroll_most(4,None);
    v.set_rows_shown(4,ROWS);
    rail(p,c,if reputation {Destination::Reputation} else {Destination::Stats});
    panel(p,c,RECORDS,if reputation {"FACTIONS"} else {"STATISTICS"});
    panel(p,c,DETAIL,if reputation {"STANDING"} else {"CHARACTER STATS"});
    let bright=c.bright();
    for (i,r) in rows.iter().enumerate().skip(v.top[4]).take(ROWS) {
        let y=FIRST+(i-v.top[4]) as f32*PITCH;
        let rect=Rect::new(190.0,y,459.0,y+PITCH-2.0);
        if i==v.selected[4] { c.boxed(p,rect,bright,Some(amber(55.0).with_alpha(0.4))); }
        else { c.line(p,190.0,y+PITCH-2.0,269.0,1.0,amber(55.0)); }
        if reputation {
            if let Some(st)=s.standings.get(i) {
                if let Some(icon)=st.icon.as_deref() { c.image(p,icon,at(195.0,y+7.0,32.0,32.0),bright); }
                label(p,c,&st.name,Rect::new(232.0,y+2.0,455.0,y+24.0),Align::Left,bright);
                label(p,c,&st.title,Rect::new(232.0,y+25.0,455.0,y+43.0),Align::Left,amber(175.0));
            }
        } else {
            label(p,c,&r.name,Rect::new(195.0,y+3.0,384.0,y+43.0),Align::Left,bright);
            label(p,c,r.value.as_deref().unwrap_or("--"),Rect::new(387.0,y+3.0,455.0,y+43.0),Align::Right,bright);
        }
        spot(p,rect,Spot::Row(i));
    }
    if rows.is_empty() { label(p,c,if reputation {"No reputations yet"} else {"No statistics available"},Rect::new(190.0,135.0,459.0,166.0),Align::Centre,bright); }
    pager(p,c,v,rows.len());
    if reputation {
        if let Some(st)=s.standings.get(v.selected[4]) {
            label(p,c,&st.name,Rect::new(482.0,86.0,896.0,122.0),Align::Left,bright);
            if let Some(icon)=st.icon.as_deref() {
                if let Some(size)=c.picture_size(icon).filter(|s|s.x>0.0 && s.y>0.0) {
                    let fit=size*(300.0/size.x).min(220.0/size.y);
                    let r=Rect::from_center_size(Vec2::new(689.0,242.0),fit);
                    c.image(p,icon,at(r.min.x,r.min.y,r.width(),r.height()),bright);
                }
            }
            field(p,c,"Standing",&st.title,365.0);
            field(p,c,"Fame",&format!("{:.1}",st.fame),402.0);
            field(p,c,"Infamy",&format!("{:.1}",st.infamy),439.0);
            if let Some((_,[fame,infamy]))=s.overview.rep_levels.iter().find(|(id,_)|*id==st.form) {
                for (y,n) in [(431.0,*fame),(468.0,*infamy)] {
                    for i in 0..3 {
                        let x=482.0+i as f32*135.0;
                        c.boxed(p,Rect::new(x,y,x+130.0,y+6.0),amber(LINE),(i<n).then_some(bright));
                    }
                }
            }
        }
    } else {
        label(p,c,&s.name,Rect::new(482.0,86.0,896.0,121.0),Align::Left,bright);
        field(p,c,"Level",&s.level.map_or("--".into(),|n|n.to_string()),136.0);
        field(p,c,"HP",&figures(s.hp),170.0);
        field(p,c,"AP",&figures(s.ap),204.0);
        if let Some((karma,word,_))=s.karma {
            field(p,c,"Karma",&format!("{karma:.0} ({word})"),250.0);
            if let Some(title)=&s.karma_title { field(p,c,"Karma title",title,284.0); }
        }
        if let Some(r)=rows.get(v.selected[4]) {
            c.line(p,482.0,345.0,414.0,1.0,amber(LINE));
            label(p,c,&r.name,Rect::new(482.0,359.0,896.0,397.0),Align::Left,bright);
            label(p,c,r.value.as_deref().unwrap_or("--"),Rect::new(482.0,410.0,896.0,469.0),Align::Left,bright);
        }
    }
    c.line(p,RAIL.min.x,601.0,DETAIL.max.x-RAIL.min.x,1.0,amber(LINE));
    label(p,c,&s.overview.date_time,Rect::new(50.0,605.0,440.0,631.0),Align::Left,bright);
    label(p,c,&s.overview.place,Rect::new(510.0,605.0,905.0,631.0),Align::Right,bright);
}

#[cfg(test)]
#[test]
fn unfiltered_general_rows_leave_room_for_pager() {
    const { assert!(FIRST+(ROWS as f32-1.0)*PITCH+PITCH-2.0<=568.0); }
    // Both destinations are still the native General page, with different lists.
    let mut view=StatsView::default();
    view.selected[4]=3;
    view.top[4]=2;
    view.switch();
    assert!(!view.reputation);
    assert_eq!((view.selected[4],view.top[4]),(0,0));
}
