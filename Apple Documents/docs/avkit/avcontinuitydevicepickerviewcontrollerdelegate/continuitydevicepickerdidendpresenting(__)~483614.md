---
title: "continuityDevicePickerDidEndPresenting(_:)"
path: /documentation/avkit/avcontinuitydevicepickerviewcontrollerdelegate/continuitydevicepickerdidendpresenting(_:)
url: https://developer.apple.com/documentation/avkit/avcontinuitydevicepickerviewcontrollerdelegate/continuitydevicepickerdidendpresenting(_:)
kind: method
module: AVKit
platforms: "tvOS 17.0+"
---

# continuityDevicePickerDidEndPresenting(_:)

*Instance Method*

Informs the delegate that a continuity device picker is no longer presenting its UI to a person.

**Availability:** tvOS 17.0+

```swift
optional func continuityDevicePickerDidEndPresenting(_ pickerViewController: AVContinuityDevicePickerViewController)
```

## Parameters

- `pickerViewController`: The continuity device picker that’s informing the delegate.

## See Also

### Responding to continuity device events

- [`continuityDevicePickerWillBeginPresenting(_:)`](continuitydevicepickerwillbeginpresenting(__)~87a0f3.md) — Informs the delegate that a continuity device picker is about to present its UI so that a person can select and connect a continuity device.
- [`continuityDevicePickerDidCancel(_:)`](continuitydevicepickerdidcancel(__)~02f90d.md) — Informs the delegate when a person declines to select a continuity device by dismissing an app’s continuity device picker.
- [`continuityDevicePicker(_:didConnect:)`](continuitydevicepicker(__didconnect_)~d41cf7.md) — Informs the delegate when a person selects and connects a continuity device to the system with a continuity device picker.
