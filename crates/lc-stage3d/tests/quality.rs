use super::*;

fn card(device_type: wgpu::DeviceType, backend: wgpu::Backend) -> wgpu::AdapterInfo {
    wgpu::AdapterInfo::new(device_type, backend)
}

#[test]
fn a_faster_card_starts_with_more_detail() {
    use wgpu::{Backend, DeviceType};
    let quality = |device, backend| Quality::for_card(&card(device, backend));
    assert_eq!(
        quality(DeviceType::DiscreteGpu, Backend::Dx12),
        Some(Quality::Full)
    );
    assert_eq!(
        quality(DeviceType::IntegratedGpu, Backend::Metal),
        Some(Quality::Full)
    );
    assert_eq!(
        quality(DeviceType::IntegratedGpu, Backend::Vulkan),
        Some(Quality::Light)
    );
}

#[test]
fn drawing_on_the_processor_or_with_opengl_stays_simple() {
    use wgpu::{Backend, DeviceType};
    assert_eq!(
        Quality::for_card(&card(DeviceType::Cpu, Backend::Vulkan)),
        None
    );
    assert_eq!(
        Quality::for_card(&card(DeviceType::DiscreteGpu, Backend::Gl)),
        None
    );
}

/// Whether a stage that draws a picture every `apart` is found too slow within four seconds.
fn is_found_slow(apart: Duration, is_busy: bool) -> bool {
    let (mut pace, start) = (Pace::default(), Instant::now());
    let pictures = 4000 / apart.as_millis() as u32;
    (0..pictures)
        .any(|picture| pace.is_too_slow(start + apart * picture, is_busy, Quality::Full.slowest()))
}

#[test]
fn slow_pictures_are_noticed() {
    assert!(is_found_slow(Duration::from_millis(90), true));
    assert!(!is_found_slow(Duration::from_millis(33), true));
}

#[test]
fn a_stage_that_stands_still_is_not_slow() {
    assert!(!is_found_slow(Duration::from_millis(90), false));
}

#[test]
fn a_hidden_window_is_not_slow() {
    let (mut pace, start) = (Pace::default(), Instant::now());
    let minute = Duration::from_secs(60);
    assert!(!(0..100).any(|picture| pace.is_too_slow(
        start + minute * picture,
        true,
        Quality::Full.slowest()
    )));
}

#[test]
fn every_lighter_quality_is_less_work_and_the_last_is_light() {
    let mut quality = Quality::Full;
    while let Some(lighter) = quality.lighter() {
        let (more, less) = (quality.effort(), lighter.effort());
        assert!(less.scale < more.scale && less.lamps < more.lamps);
        assert!(less.shadows < more.shadows && less.detailed_from > more.detailed_from);
        quality = lighter;
    }
    assert_eq!(quality, Quality::Light);
}
