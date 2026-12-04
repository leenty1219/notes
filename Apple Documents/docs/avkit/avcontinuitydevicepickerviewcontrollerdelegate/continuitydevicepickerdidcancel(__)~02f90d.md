---
title: "continuityDevicePickerDidCancel(_:)"
path: /documentation/avkit/avcontinuitydevicepickerviewcontrollerdelegate/continuitydevicepickerdidcancel(_:)
url: https://developer.apple.com/documentation/avkit/avcontinuitydevicepickerviewcontrollerdelegate/continuitydevicepickerdidcancel(_:)
kind: method
module: AVKit
platforms: "tvOS 17.0+"
---

# continuityDevicePickerDidCancel(_:)

*Instance Method*

Informs the delegate when a person declines to select a continuity device by dismissing an app’s continuity device picker.

**Availability:** tvOS 17.0+

```swift
optional func continuityDevicePickerDidCancel(_ pickerViewController: AVContinuityDevicePickerViewController)
```

## Parameters

- `pickerViewController`: The continuity device picker that’s informing the delegate.

## See Also

### Responding to continuity device events

- [`continuityDevicePickerWillBeginPresenting(_:)`](continuitydevicepickerwillbeginpresenting(__)~87a0f3.md) — Informs the delegate that a continuity device picker is about to present its UI so that a person can select and connect a continuity device.
- [`continuityDevicePicker(_:didConnect:)`](continuitydevicepicker(__didconnect_)~d41cf7.md) — Informs the delegate when a person selects and connects a continuity device to the system with a continuity device picker.
- [`continuityDevicePickerDidEndPresenting(_:)`](continuitydevicepickerdidendpresenting(__)~483614.md) — Informs the delegate that a continuity device picker is no longer presenting its UI to a person.
