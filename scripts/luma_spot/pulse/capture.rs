//! Used only in an isolated copy of src/native, replacing promo.rs in that copy.
use crate::*;
use std::fs;
pub unsafe fn export(destination:&str)->Result<(),String>{
 let dir=PathBuf::from(destination);
 let demo=dir.join("demo");
 fs::create_dir_all(&demo).map_err(|e|e.to_string())?;
 std::env::set_var("LUMA_DATA",demo);
 let mut a=App::new(null_mut(),8.,true)?;
 let mut r=a.renderer.take().unwrap();
 a.state.context_aware=true;
 a.state.expressions=true;
 a.state.mascot=true;
 a.last_power=(1,94);
 a.media=MediaState{title:"Pulse".into(),artist:"Luma Studio".into(),available:true,duration:183000,position:73000,playing:true,..Default::default()};
 r.load_image("album",include_bytes!("../../assets/luma-artwork.png"));
 a.current_art=1;
 a.play_fade.finish(true);
 for frame in 0..1080 {
    let t=frame as f32/60.;
    if (frame>0 && frame<198) || (frame>251 && frame<315) || frame>945 {continue;}
    let now=Instant::now();
    let at=|d:f32| now-Duration::from_secs_f32(d.max(0.));
    let shape=|sec:f32,d:f32,from,to,closing|motion::ShapeMotion{start:at(t-sec),duration:Duration::from_secs_f32(d),from,to,closing};
    a.expanded=(6.25..10.5).contains(&t);
    a.page=if t<9.0 {0} else {1};
    a.eyes.start=if t<4.1 {Some(at(0.82+(t-1.5).max(0.)*1.10))}else if t>=14.0 {Some(at(t-13.25))}else{None};
    a.media.playing=(4.1..10.5).contains(&t);
    a.media.sampled=now;
    a.media.position=73000+((t-4.1).max(0.)*1000.) as u64;
    a.visualizer_started=at(t*1.25);
    a.track_since=at(t-4.1);
    a.transition=if (9.0..9.31).contains(&t){Some(Transition{from:0,direction:1.,start:at(t-9.)})}else{None};
    a.open_anim=if (6.25..6.68).contains(&t){Some(shape(6.25,0.43,(150.,30.),(420.,164.),false))}
      else if (10.19..10.5).contains(&t){Some(shape(10.19,0.31,(420.,164.),(150.,30.),true))}
      else if (12.0..12.4).contains(&t){Some(shape(12.,0.4,(150.,30.),(360.,60.),false))}
      else {None};
    a.nav_footer=(7.72..9.2).contains(&t);
    a.dot_fade.finish(a.nav_footer);
    if (7.72..7.98).contains(&t){a.dot_fade.finish(false);a.dot_fade.set(true);a.dot_fade.start=Some(at((t-7.72)*0.52));}
    if (9.20..9.38).contains(&t){a.dot_fade.finish(true);a.dot_fade.set(false);a.dot_fade.start=Some(at((t-9.20)*0.75));}
    a.hover_buttons.clear();
    a.hover_target=None;
    for (id,from,to) in [(6,7.85,7.99),(5,7.99,8.10),(4,8.1,8.21),(3,8.21,8.32),(2,8.32,8.45),(1,8.45,9.13)]{
        if t>=from && t<to+0.15 {
            let on=t<to;
            if on {a.hover_target=Some(Action::Dot(id));}
            a.hover_buttons.push((Action::Dot(id),if on{0.}else{1.},if on{1.}else{0.},at(t-if on{from}else{to})));
        }
    }
    if (9.76..10.18).contains(&t){a.hover_target=Some(Action::FocusToggle);a.hover_buttons.push((Action::FocusToggle,0.,1.,at(t-9.76)));}
    if frame==600 {a.focus.toggle();}
    if (10.32..10.5).contains(&t){
        a.focus_digits=Some(2+(1497.*((10.5-t)/0.18).powi(2)) as u64);
    }
    if (10.5..12.).contains(&t){
        a.focus_digits=Some(if t<11.{2}else{1});
        a.focus_roll=if (11.0..11.17).contains(&t){Some(at(t-11.))}else{None};
    }
    if frame==720 {a.focus.set_mode(1);}
    a.peek=if (12.0..14.).contains(&t){Some(Peek{kind:PeekKind::Normal,avatar:notice_eyes::Face::FocusComplete,started:at(t-12.),until:now+Duration::from_secs(5),title:"Focus complete".into(),subtitle:"Time for a 5 min break".into(),color:MINT,water:false})}else{None};
    ui::draw(&mut a,&mut r);
    r.save_png(&dir.join(format!("{frame:04}.png")))?;
 }
 Ok(())
}
