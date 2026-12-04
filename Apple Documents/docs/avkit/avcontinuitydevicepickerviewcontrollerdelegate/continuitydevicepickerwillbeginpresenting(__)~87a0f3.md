---
title: "continuityDevicePickerWillBeginPresenting(_:)"
path: /documentation/avkit/avcontinuitydevicepickerviewcontrollerdelegate/continuitydevicepickerwillbeginpresenting(_:)
url: https://developer.apple.com/documentation/avkit/avcontinuitydevicepickerviewcontrollerdelegate/continuitydevicepickerwillbeginpresenting(_:)
kind: method
module: AVKit
platforms: "tvOS 17.0+"
---

# continuityDevicePickerWillBeginPresenting(_:)

*Instance Method*

Informs the delegate that a continuity device picker is about to present its UI so that a person can select and connect a continuity device.

**Availability:** tvOS 17.0+

```swift
optional func continuityDevicePickerWillBeginPresenting(_ pickerViewController: AVContinuityDevicePickerViewController)
```

## Parameters

- `pickerViewController`: The continuity device picker that’s informing the delegate.

## See Also

### Responding to continuity device events

- [`continuityDevicePickerDidCancel(_:)`](continuitydevicepickerdidcancel(__)~02f90d.md) — Informs the delegate when a person declines to select a continuity device by dismissing an app’s continuity device picker.
- [`continuityDevicePicker(_:didConnect:)`](continuitydevicepicker(__didconnect_)~d41cf7.md) — Informs the delegate when a person selects and connects a continuity device to the system with a continuity device picker.
- [`continuityDevicePickerDidEndPresenting(_:)`](continuitydevicepickerdidendpresenting(__)~483614.md) — Informs the delegate that a continuity device picker is no longer presenting its UI to a person.
