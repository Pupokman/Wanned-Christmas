// One immutable DirectComposition surface per snowflake design. A sparse snowfall may
// rebind a visual offscreen. No full-screen uploads or software D3D fallback.
use crate::{art::Img, weather::Weather};
use windows::{
    core::{Interface, Result},
    Win32::{
        Foundation::{HMODULE, HWND, POINT},
        Graphics::{
            Direct3D::D3D_DRIVER_TYPE_HARDWARE,
            Direct3D11::*,
            DirectComposition::*,
            Dxgi::{Common::*, IDXGIDevice, IDXGISurface},
        },
    },
};
pub struct Scene {
    dev: IDCompositionDevice,
    context: ID3D11DeviceContext,
    _target: IDCompositionTarget,
    _root: IDCompositionVisual,
    flakes: Vec<IDCompositionVisual>,
    textures: Vec<IDCompositionSurface>,
}
impl Scene {
    pub unsafe fn new(hwnd: *mut std::ffi::c_void, imgs: &[Img], n: usize) -> Result<Self> {
        let (mut device, mut context) = (None, None);
        D3D11CreateDevice(
            None,
            D3D_DRIVER_TYPE_HARDWARE,
            HMODULE::default(),
            D3D11_CREATE_DEVICE_BGRA_SUPPORT,
            None,
            D3D11_SDK_VERSION,
            Some(&mut device),
            None,
            Some(&mut context),
        )?;
        let dx: IDXGIDevice = device.unwrap().cast()?;
        let ct = context.unwrap();
        let dev: IDCompositionDevice = DCompositionCreateDevice(&dx)?;
        let target = dev.CreateTargetForHwnd(HWND(hwnd), true)?;
        let root = dev.CreateVisual()?;
        let surfaces = Self::upload(&dev, &ct, imgs)?;
        let mut flakes = Vec::with_capacity(n);
        for i in 0..n {
            let visual = dev.CreateVisual()?;
            visual.SetContent(&surfaces[i % imgs.len()])?;
            root.AddVisual(&visual, true, None)?;
            flakes.push(visual)
        }
        target.SetRoot(&root)?;
        Ok(Self {
            dev,
            _target: target,
            context: ct,
            _root: root,
            flakes,
            textures: surfaces,
        })
    }
    unsafe fn upload(
        dev: &IDCompositionDevice,
        ct: &ID3D11DeviceContext,
        imgs: &[Img],
    ) -> Result<Vec<IDCompositionSurface>> {
        let mut surfaces = vec![];
        for im in imgs {
            let (w, h) = (im.w as u32, im.h as u32);
            let surface = dev.CreateSurface(
                w,
                h,
                DXGI_FORMAT_B8G8R8A8_UNORM,
                DXGI_ALPHA_MODE_PREMULTIPLIED,
            )?;
            let mut off = POINT::default();
            let view: IDXGISurface = surface.BeginDraw(None, &mut off)?;
            let tex: ID3D11Texture2D = view.cast()?;
            let area = D3D11_BOX {
                left: off.x as u32,
                top: off.y as u32,
                right: off.x as u32 + w,
                bottom: off.y as u32 + h,
                front: 0,
                back: 1,
            };
            ct.UpdateSubresource(&tex, 0, Some(&area), im.p.as_ptr().cast(), w * 4, 0);
            drop(tex);
            drop(view);
            surface.EndDraw()?;
            surfaces.push(surface);
        }
        Ok(surfaces)
    }
    pub unsafe fn restyle(&mut self, imgs: &[Img]) -> Result<()> {
        let textures = Self::upload(&self.dev, &self.context, imgs)?;
        for (i, v) in self.flakes.iter().enumerate() {
            v.SetContent(&textures[i % textures.len()])?;
        }
        self.dev.Commit()?;
        self.textures = textures;
        Ok(())
    }
    pub unsafe fn update(&self, w: &Weather) -> Result<()> {
        for &(i, tex) in &w.changes {
            self.flakes[i].SetContent(&self.textures[tex])?;
        }
        for (v, s) in self.flakes.iter().zip(&w.drops) {
            v.SetOffsetX2(s.x)?;
            v.SetOffsetY2(s.y)?;
        }
        self.dev.Commit()
    }
}
