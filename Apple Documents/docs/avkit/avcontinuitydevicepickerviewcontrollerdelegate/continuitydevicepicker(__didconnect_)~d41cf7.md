---
title: "continuityDevicePicker(_:didConnect:)"
path: /documentation/avkit/avcontinuitydevicepickerviewcontrollerdelegate/continuitydevicepicker(_:didconnect:)
url: https://developer.apple.com/documentation/avkit/avcontinuitydevicepickerviewcontrollerdelegate/continuitydevicepicker(_:didconnect:)
kind: method
module: AVKit
platforms: "tvOS 17.0+"
---

# continuityDevicePicker(_:didConnect:)

*Instance Method*

Informs the delegate when a person selects and connects a continuity device to the system with a continuity device picker.

**Availability:** tvOS 17.0+

```swift
optional func continuityDevicePicker(_ pickerViewController: AVContinuityDevicePickerViewController, didConnect device: AVContinuityDevice)
```

## Parameters

- `pickerViewController`: The continuity device picker that’s connecting `device` to the system.
- `device`: A continuity device that’s connecting to the system.

## See Also

### Responding to continuity device events

- [`continuityDevicePickerWillBeginPresenting(_:)`](continuitydevicepickerwillbeginpresenting(__)~87a0f3.md) — Informs the delegate that a continuity device picker is about to present its UI so that a person can select and connect a continuity device.
- [`continuityDevicePickerDidCancel(_:)`](continuitydevicepickerdidcancel(__)~02f90d.md) — Informs the delegate when a person declines to select a continuity device by dismissing an app’s continuity device picker.
- [`continuityDevicePickerDidEndPresenting(_:)`](continuitydevicepickerdidendpresenting(__)~483614.md) — Informs the delegate that a continuity device picker is no longer presenting its UI to a person.
