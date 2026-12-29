//! Native Unfiltered panel rasterizer. Original layout and clean-room projective mapping.
//! Reuses the engine's bundled font and existing swash dependency; no game art is shipped.
use bevy::asset::RenderAssetUsages;
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
use swash::scale::{Render, ScaleContext, Source};
use swash::FontRef;

const W: usize = 512;
const H: usize = 192;
const MARGIN: f32 = 0.14;
pub(super) const VITAL_BAR_WIDTH:u16=232;
const AMBER: [u8; 3] = [202, 156, 82];

#[derive(Clone, Debug)]
pub(super) struct Silhouette {
    pub width: usize,
    pub height: usize,
    pub alpha: Vec<u8>,
}

impl Silhouette {
    /// Fit the real occupied bounds instead of the transparent raster canvas.
    /// This keeps short weapons legible without distorting their proportions.
    pub(super) fn trimmed(self)->Option<Self>{
        if self.width==0 || self.height==0 || self.width.checked_mul(self.height)!=Some(self.alpha.len()){return None;}
        let (mut x0,mut y0,mut x1,mut y1)=(self.width,self.height,0,0);
        for (i,&alpha) in self.alpha.iter().enumerate(){
            if alpha==0 {continue;}
            let (x,y)=(i%self.width,i/self.width);
            x0=x0.min(x);y0=y0.min(y);x1=x1.max(x);y1=y1.max(y);
        }
        if x0>x1 || y0>y1{return None;}
        let (width,height)=(x1-x0+1,y1-y0+1);
        let mut alpha=Vec::with_capacity(width*height);
        for y in y0..=y1{alpha.extend_from_slice(&self.alpha[y*self.width+x0..=y*self.width+x1]);}
        Some(Self {width,height,alpha})
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Geometry {
    pub depth: f32,
    pub lift: f32,
    pub opacity: f32,
    pub scale: f32,
    pub inset: f32,
    pub bottom: f32,
    pub ink: [u8; 3],
}
impl Default for Geometry {
    fn default() -> Self {
        Self { depth: 0.18, lift: 0.09, opacity: 0.72, scale: 1.28, inset: 4.5, bottom: 6.0, ink: AMBER }
    }
}
fn number(name: &str, fallback: f32, min: f32, max: f32) -> f32 {
    std::env::var(name).ok().and_then(|v| v.parse::<f32>().ok())
        .filter(|v| v.is_finite()).map_or(fallback, |v| v.clamp(min, max))
}
fn parse_color(value: &str) -> Option<[u8; 3]> {
    let value = value.strip_prefix('#').unwrap_or(value);
    if value.len() != 6 || !value.is_ascii() { return None; }
    Some([u8::from_str_radix(&value[0..2], 16).ok()?, u8::from_str_radix(&value[2..4], 16).ok()?, u8::from_str_radix(&value[4..6], 16).ok()?])
}

impl Geometry {
    pub fn from_env() -> Self {
        let d = Self::default();
        Self {
            depth: number("NVF_UNFILTERED_HUD_DEPTH", d.depth, 0.0, 0.35),
            lift: number("NVF_UNFILTERED_HUD_LIFT", d.lift, 0.0, 0.12),
            opacity: number("NVF_UNFILTERED_HUD_OPACITY", d.opacity, 0.0, 1.0),
            scale: number("NVF_UNFILTERED_HUD_SCALE", d.scale, 0.75, 1.5),
            inset: number("NVF_UNFILTERED_HUD_INSET", d.inset, 2.0, 10.0),
            bottom: number("NVF_UNFILTERED_HUD_BOTTOM", d.bottom, 3.0, 20.0),
            ink: std::env::var("NVF_UNFILTERED_HUD_COLOR").ok().and_then(|v| parse_color(&v)).unwrap_or(d.ink),
        }
    }

    // Inverse homography in normalized coordinates. The outer edge is near;
    // the inner edge recedes and rises. Mirror the geometry, not the lettering.
    fn inverse(self, x: f32, y: f32, right: bool) -> (f32, f32) {
        let x = if right { 1.0 - x } else { x };
        let u = x / (1.0 + self.depth - self.depth * x);
        let v = 0.5 + (y - 0.5 + self.lift * x) * (1.0 + self.depth * u);
        (if right { 1.0 - u } else { u }, v)
    }
}

struct Canvas(Vec<u8>);
impl Canvas {
    fn new() -> Self { Self(vec![0; W * H * 4]) }
    fn pixel(&mut self, x: i32, y: i32, rgb: [u8; 3], alpha: u8) {
        if x < 0 || y < 0 || x >= W as i32 || y >= H as i32 || alpha == 0 { return; }
        let i = (y as usize * W + x as usize) * 4;
        if alpha==255 || self.0[i+3]==0 {
            self.0[i..i+4].copy_from_slice(&[rgb[0],rgb[1],rgb[2],alpha]);
            return;
        }
        let a = f32::from(alpha) / 255.0;
        let b = f32::from(self.0[i + 3]) / 255.0 * (1.0 - a);
        let total = a + b;
        for (c, value) in rgb.iter().enumerate() {
            self.0[i+c] = ((f32::from(*value)*a + f32::from(self.0[i+c])*b)/total).round() as u8;
        }
        self.0[i+3] = (total * 255.0).round() as u8;
    }
    fn rect(&mut self, x: i32, y: i32, w: i32, h: i32, rgb: [u8; 3], alpha: u8) {
        for py in y..y+h { for px in x..x+w { self.pixel(px, py, rgb, alpha); } }
    }
    fn text(&mut self, text: &str, x: f32, baseline: i32, size: f32, right: bool, ink: [u8; 3]) -> Option<()> {
        let font = FontRef::from_index(crate::vector_font::FONT_BYTES, 0)?;
        let metrics = font.glyph_metrics(&[]).scale(size);
        let ids: Vec<_> = text.chars().map(|c| font.charmap().map(c)).collect();
        if ids.contains(&0) { return None; }
        let width: f32 = ids.iter().map(|id| metrics.advance_width(*id)).sum();
        let mut pen = if right { x - width } else { x };
        let mut ctx = ScaleContext::new();
        let mut scaler = ctx.builder(font).size(size).build();
        for (ch, id) in text.chars().zip(ids) {
            if let Some(glyph) = Render::new(&[Source::Outline]).render(&mut scaler, id) {
                let p = glyph.placement;
                if glyph.data.len() != p.width as usize * p.height as usize { return None; }
                for gy in 0..p.height as usize {
                    for gx in 0..p.width as usize {
                        self.pixel(pen.round() as i32 + p.left + gx as i32,
                            baseline - p.top + gy as i32, ink,
                            glyph.data[gy * p.width as usize + gx]);
                    }
                }
            } else if !ch.is_whitespace() { return None; }
            pen += metrics.advance_width(id);
        }
        Some(())
    }
    /// A thin subdued rim, matching the reference's low-key panel rather
    /// than the bright stock brackets. Every edge is warped with the text.
    fn backing(&mut self,geo:Geometry){
        self.rect(2,2,508,188,[9,8,6],(geo.opacity*255.0).round() as u8);
        let rim=(geo.opacity*105.0).round() as u8;
        self.rect(2,2,508,2,geo.ink,rim);
        self.rect(2,188,508,2,geo.ink,rim);
        self.rect(2,4,2,184,geo.ink,rim);
        self.rect(508,4,2,184,geo.ink,rim);
    }

    fn image(self, geo: Geometry, right: bool, warp: &mut WarpCache) -> Image {
        let warped=warp.render(&self.0,geo,right);
        Image::new(Extent3d { width: W as u32, height: H as u32, depth_or_array_layers: 1 },
            TextureDimension::D2, warped, TextureFormat::Rgba8UnormSrgb, RenderAssetUsages::default())
    }
}

/// Geometry-only lookup: two bounded maps, one per live corner panel.
/// Cache coordinates and interpolation weights, not any player statistics.
/// Rebuild only when the homography changes, not when HP/AP/ammo changes.
#[derive(Default)]
pub(super) struct WarpCache {
    key:Option<(f32,f32,bool)>,
    taps:Vec<WarpTap>,
}
#[derive(Clone,Copy)]
struct WarpTap {
    dst:usize,
    src:[usize;4],
    weight:[f32;4],
}
impl WarpCache {
    fn prepare(&mut self,geo:Geometry,right:bool) {
        let key=(geo.depth,geo.lift,right);
        if self.key==Some(key){return;}
        self.taps.clear();
        for y in 0..H {
            for x in 0..W {
                let px=x as f32/(W-1) as f32;
                let py=(y as f32/(H-1) as f32-MARGIN)/(1.0-2.0*MARGIN);
                let (u,v)=geo.inverse(px,py,right);
                if !(0.0..=1.0).contains(&u)||!(0.0..=1.0).contains(&v){continue;}
                let (src,weight)=sample_taps(W,H,u*(W-1) as f32,v*(H-1) as f32);
                self.taps.push(WarpTap{dst:(y*W+x)*4,src,weight});
            }
        }
        self.key=Some(key);
    }
    fn render(&mut self,source:&[u8],geo:Geometry,right:bool)->Vec<u8> {
        self.prepare(geo,right);
        let mut pixels=vec![0;W*H*4];
        for tap in &self.taps{
            let rgba=blend_taps(source,tap.src,tap.weight);
            pixels[tap.dst..tap.dst+4].copy_from_slice(&rgba);
        }
        pixels
    }
}

/// Bilinear interpolation in premultiplied-alpha space. Transparent pixels
/// do not contaminate the edge colour with black, and diagonal text, bars
/// and rims are sampled by one common transform.
fn sample_taps(w:usize,h:usize,x:f32,y:f32)->([usize;4],[f32;4]) {
    let x0=(x.floor() as usize).min(w-1);
    let y0=(y.floor() as usize).min(h-1);
    let x1=(x0+1).min(w-1);
    let y1=(y0+1).min(h-1);
    let fx=x.fract();
    let fy=y.fract();
    ([(y0*w+x0)*4,(y0*w+x1)*4,(y1*w+x0)*4,(y1*w+x1)*4],
        [(1.0-fx)*(1.0-fy),fx*(1.0-fy),(1.0-fx)*fy,fx*fy])
}

fn blend_taps(src:&[u8],indices:[usize;4],weights:[f32;4])->[u8;4] {
    let mut alpha=0.0;
    let mut rgb=[0.0;3];
    for (i,weight) in indices.into_iter().zip(weights){
        let a=f32::from(src[i+3])*weight;
        alpha+=a;
        for (c,total) in rgb.iter_mut().enumerate(){*total+=f32::from(src[i+c])*a;}
    }
    if alpha<=0.0 {return [0;4];}
    [(rgb[0]/alpha).round() as u8,(rgb[1]/alpha).round() as u8,
        (rgb[2]/alpha).round() as u8,alpha.round() as u8]
}

/// The compass backing follows the same normalized arc as its ticks.
pub(super) fn compass_rail(ink:[u8;3]) -> Image {
    let mut canvas = Canvas::new();
    for x in 10..502 {
        // The rail image occupies 126% of the parent height and 100% of
        // its width; the shared arc places ticks within the same 96% span.
        let outward=((x as f32/(W-1) as f32-0.5)/0.48).clamp(-1.0,1.0);
        let y=((crate::compass::unfiltered_arc_y(outward)-6.0)*H as f32/126.0).round() as i32;
        let fade = (1.0 - outward.abs().powi(12)).clamp(0.0, 1.0);
        canvas.rect(x, y, 1, 84, [9, 8, 6], (190.0 * fade).round() as u8);
        canvas.rect(x, y, 1, 3, ink, (145.0 * fade).round() as u8);
        canvas.rect(x, y + 81, 1, 3, ink, (80.0 * fade).round() as u8);
    }
    Image::new(Extent3d { width: W as u32, height: H as u32, depth_or_array_layers: 1 },
        TextureDimension::D2, canvas.0, TextureFormat::Rgba8UnormSrgb, RenderAssetUsages::default())
}

/// All visible elements are rendered into one source texture, then warped together.
pub(super) fn vitals(hp: Option<super::unfiltered::Reading>, ap: Option<super::unfiltered::Reading>, geo: Geometry, warp:&mut WarpCache) -> Option<Image> {
    let mut canvas = Canvas::new();
    canvas.backing(geo);
    // Reference layout: label, restrained central bar and current/max digits
    // on the SAME row. Do not separate bars from their numerical readings.
    let font=FontRef::from_index(crate::vector_font::FONT_BYTES,0)?;
    let metrics=font.glyph_metrics(&[]).scale(38.0);
    for (name,value,baseline) in [("HP",hp,65),("AP",ap,151)]{
        let Some(value)=value else{continue;};
        let label=value.label();
        let width:f32=label.chars().map(|ch|metrics.advance_width(font.charmap().map(ch))).sum();
        let size=38.0*(144.0/width.max(1.0)).min(1.0);
        canvas.text(name,18.0,baseline,38.0,false,geo.ink)?;
        canvas.text(&label,492.0,baseline,size,true,geo.ink)?;
        canvas.rect(104,baseline-24,i32::from(VITAL_BAR_WIDTH),17,geo.ink,48);
        canvas.rect(104,baseline-24,(f32::from(VITAL_BAR_WIDTH)*value.share()).round() as i32,17,geo.ink,230);
    }
    Some(canvas.image(geo, false,warp))
}
/// Sample the coverage of the actual mask. When reduced, average the source
/// pixel area rather than skipping narrow sights or attachment geometry.
/// When enlarged, use linear interpolation at pixel centres.
fn mask_coverage(mask:&Silhouette,x:usize,y:usize,w:usize,h:usize)->u8 {
    if w>=mask.width && h>=mask.height {
        let sx=((x as f32+0.5)*mask.width as f32/w as f32-0.5).clamp(0.0,(mask.width-1) as f32);
        let sy=((y as f32+0.5)*mask.height as f32/h as f32-0.5).clamp(0.0,(mask.height-1) as f32);
        let x0=sx.floor() as usize;let y0=sy.floor() as usize;
        let x1=(x0+1).min(mask.width-1);let y1=(y0+1).min(mask.height-1);
        let sample=|x,y|f32::from(mask.alpha[y*mask.width+x]);
        let a=sample(x0,y0)*(1.0-sx.fract())+sample(x1,y0)*sx.fract();
        let b=sample(x0,y1)*(1.0-sx.fract())+sample(x1,y1)*sx.fract();
        return (a*(1.0-sy.fract())+b*sy.fract()).round() as u8;
    }
    let left=x as f64*mask.width as f64/w as f64;
    let right=(x+1) as f64*mask.width as f64/w as f64;
    let top=y as f64*mask.height as f64/h as f64;
    let bottom=(y+1) as f64*mask.height as f64/h as f64;
    let mut sum=0.0;
    for sy in top.floor() as usize..(bottom.ceil() as usize).min(mask.height){
        let wy=(bottom.min((sy+1) as f64)-top.max(sy as f64)).max(0.0);
        for sx in left.floor() as usize..(right.ceil() as usize).min(mask.width){
            let wx=(right.min((sx+1) as f64)-left.max(sx as f64)).max(0.0);
            sum+=f64::from(mask.alpha[sy*mask.width+sx])*wx*wy;
        }
    }
    (sum/((right-left)*(bottom-top))).round() as u8
}

/// Reuse resampled coverage during shots/reloads. The caller clears the
/// cache whenever the equipped model identity or local asset context changes.
#[derive(Default)]
pub(super) struct MaskScaleCache {
    room:usize,
    mask:Option<Silhouette>,
}
impl MaskScaleCache {
    fn fit(&mut self,mask:Option<&Silhouette>,room:usize)->Option<&Silhouette>{
        let Some(mask)=mask.filter(|m|m.width>0 && m.height>0 && m.width.checked_mul(m.height)==Some(m.alpha.len())) else {
            self.mask=None;
            return None;
        };
        if self.room!=room || self.mask.is_none(){
            let scale=(430.0/mask.width as f32).min(room as f32/mask.height as f32);
            let width=((mask.width as f32*scale).round() as usize).clamp(1,430);
            let height=((mask.height as f32*scale).round() as usize).clamp(1,room);
            let mut alpha=Vec::with_capacity(width*height);
            for y in 0..height {
                for x in 0..width {alpha.push(mask_coverage(mask,x,y,width,height));}
            }
            self.mask=Some(Silhouette{width,height,alpha});
            self.room=room;
        }
        self.mask.as_ref()
    }
}

/// Draw an actual weapon-specific alpha mask when supplied, never reverse the
/// weapon image or glyphs. Missing art uses an explicitly generic equipment symbol.
pub(super) fn weapon(ammo: Option<&str>, condition: Option<u16>, mask: Option<&Silhouette>, geo: Geometry,warp:&mut WarpCache,scaled:&mut MaskScaleCache) -> Option<Image> {
    let mut canvas = Canvas::new();
    canvas.backing(geo);
    let room_h=if condition.is_some(){94}else if ammo.is_some(){110}else{142};
    if let Some(mask)=scaled.fit(mask,room_h){
        let x=(W-mask.width)/2;
        let y=8+(room_h-mask.height)/2;
        for dy in 0..mask.height {
            for dx in 0..mask.width {
                canvas.pixel((x+dx) as i32,(y+dy) as i32,geo.ink,mask.alpha[dy*mask.width+dx]);
            }
        }
    } else {
        // Original abstract equipment pictogram, not a purported model-specific silhouette.
        canvas.rect(214, 27, 84, 5, geo.ink, 180);
        canvas.rect(214, 88, 84, 5, geo.ink, 180);
        canvas.rect(214, 27, 5, 66, geo.ink, 180);
        canvas.rect(293, 27, 5, 66, geo.ink, 180);
        canvas.rect(239, 52, 34, 16, geo.ink, 230);
    }
    if let Some(ammo) = ammo {
        let font = FontRef::from_index(crate::vector_font::FONT_BYTES, 0)?;
        let size = 43.0;
        let metrics = font.glyph_metrics(&[]).scale(size);
        let width: f32 = ammo.chars().map(|c| metrics.advance_width(font.charmap().map(c))).sum();
        let fit = (468.0 / width.max(1.0)).min(1.0);
        let baseline = if condition.is_some() { 137 } else { 158 };
        canvas.text(ammo, (W as f32 - width * fit) / 2.0, baseline, size * fit, false, geo.ink)?;
    }
    if let Some(condition) = condition {
        canvas.text("CND", 24.0, 175, 29.0, false, geo.ink)?;
        canvas.text(&format!("{condition}%"), 488.0, 175, 29.0, true, geo.ink)?;
        canvas.rect(114, 160, 269, 11, geo.ink, 48);
        canvas.rect(114, 160, (269.0 * f32::from(condition) / 100.0).round() as i32, 11, geo.ink, 255);
        let jam_mark = 114 + (269.0 * super::JAM_CONDITION).round() as i32;
        canvas.rect(jam_mark, 158, 3, 15, [22, 16, 8], 255);
    }
    Some(canvas.image(geo, true,warp))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn inward_is_projective_and_mirrored_without_reversing_text() {
        let g = Geometry::default();
        let (outer_top, outer_bottom) = (g.inverse(0.0, 0.0, false).1, g.inverse(0.0, 1.0, false).1);
        let (inner_top, inner_bottom) = (g.inverse(1.0, 0.0, false).1, g.inverse(1.0, 1.0, false).1);
        assert!(inner_bottom - inner_top > outer_bottom - outer_top);
        let (u,v) = g.inverse(0.3, 0.4, false);
        let (ru,rv) = g.inverse(0.7, 0.4, true);
        assert!((u + ru - 1.0).abs() < 1e-5 && (v-rv).abs() < 1e-5);
    }
    #[test]
    fn silhouette_resampling_preserves_thin_coverage_and_original_edges() {
        let mask=Silhouette{width:4,height:1,alpha:vec![0,255,0,0]};
        assert_eq!(mask_coverage(&mask,0,0,1,1),64);
        assert_eq!(mask_coverage(&mask,0,0,2,1),128);
        assert_eq!(mask_coverage(&mask,1,0,2,1),0);
        assert_eq!(mask_coverage(&mask,1,0,4,1),255);
        assert_eq!(mask_coverage(&mask,0,0,8,2),0);
        assert_eq!(mask_coverage(&mask,7,1,8,2),0);
    }
    #[test]
    fn fitted_mask_reuses_coverage_until_room_or_model_changes() {
        let mask=Silhouette{width:3,height:2,alpha:vec![0,255,255,0,255,0]};
        let mut cache=MaskScaleCache::default();
        let first=cache.fit(Some(&mask),94).unwrap().alpha.as_ptr();
        assert_eq!(first,cache.fit(Some(&mask),94).unwrap().alpha.as_ptr());
        let next=cache.fit(Some(&mask),142).unwrap();
        assert_eq!(next.height,142);
        assert!(cache.fit(None,142).is_none());
    }
    #[test]
    fn color_validation_and_weapon_mask() {
        assert_eq!(parse_color("#ca9c52"), Some(AMBER));
        assert!(parse_color("invalid").is_none());
        let mask = Silhouette { width: 2, height: 1, alpha: vec![255, 0] };
        let image = weapon(Some("15/15 | 90"), Some(63), Some(&mask), Geometry::default(),&mut WarpCache::default(),&mut MaskScaleCache::default()).unwrap();
        assert_eq!(image.data.unwrap().len(), W * H * 4);
    }
    #[test]
    fn trim_preserves_exact_shape_and_removes_only_transparent_border() {
        let mask=Silhouette{width:4,height:3,alpha:vec![0,0,0,0,0,255,90,0,0,0,0,0]};
        let cropped=mask.trimmed().unwrap();
        assert_eq!((cropped.width,cropped.height),(2,1));
        assert_eq!(cropped.alpha,vec![255,90]);
        assert!(Silhouette{width:1,height:1,alpha:vec![0]}.trimmed().is_none());
    }
    #[test]
    fn bilinear_edges_keep_colour_and_alpha_without_dark_fringe() {
        let pixels=[202,156,82,255,0,0,0,0,0,0,0,0,0,0,0,0];
        let sample=|x,y|{let (src,weights)=sample_taps(2,2,x,y);blend_taps(&pixels,src,weights)};
        assert_eq!(sample(0.0,0.0),[202,156,82,255]);
        assert_eq!(sample(0.5,0.5),[202,156,82,64]);
        assert_eq!(sample(1.0,1.0),[0,0,0,0]);
    }

    #[test]
    fn cached_warp_is_identical_and_invalidates_only_for_geometry() {
        let mut warp=WarpCache::default();
        let geo=Geometry::default();
        let mut source=Canvas::new();
        source.backing(geo);
        let first=warp.render(&source.0,geo,false);
        let key=warp.key;
        let pointer=warp.taps.as_ptr();
        assert_eq!(first,warp.render(&source.0,geo,false));
        let moved=Geometry{inset:7.0,scale:1.0,..geo};
        assert_eq!(first,warp.render(&source.0,moved,false));
        assert_eq!(key,warp.key);
        assert_eq!(pointer,warp.taps.as_ptr());
        let next=warp.render(&source.0,Geometry{depth:0.35,..geo},false);
        assert_ne!(first,next);
        let right=warp.render(&source.0,geo,true);
        assert_ne!(first,right);
    }

    #[test]
    fn actual_font_and_bars_produce_visible_texture() {
        let img = vitals(super::super::unfiltered::Reading::new(55.0,100.0), None, Geometry::default(),&mut WarpCache::default()).unwrap();
        let rgba = img.data.unwrap();
        assert_eq!(rgba.len(), W*H*4);
        assert!(rgba.as_chunks::<4>().0.iter().any(|p| p[0] > 170 && p[3] > 0));
        assert!(rgba.as_chunks::<4>().0.iter().any(|p| p[3] == 0));
    }
}
