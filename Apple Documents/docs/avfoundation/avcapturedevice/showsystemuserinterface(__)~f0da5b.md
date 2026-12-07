---
title: "showSystemUserInterface(_:)"
path: /documentation/avfoundation/avcapturedevice/showsystemuserinterface(_:)
url: https://developer.apple.com/documentation/avfoundation/avcapturedevice/showsystemuserinterface(_:)
kind: method
module: AVFoundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 17.0+"
---

# showSystemUserInterface(_:)

*Type Method*

Displays the system’s user interface to configure video effects or microphone modes.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 17.0+

```swift
class func showSystemUserInterface(_ systemUserInterface: AVCaptureDevice.SystemUserInterface)
```

## Parameters

- `systemUserInterface`: The system user interface to present.

## Discussion

Use this method to prompt the user to make changes to Video Effects (such as Center Stage or Portrait Effect) or Microphone Modes. It presents the system user interface and deep links to the appropriate module.

Calling this method isn’t a blocking operation. After the system presents the indicated user interface, control returns immediately to the app.

## See Also

### Presenting the configuration user interface

- [`AVCaptureDevice.SystemUserInterface`](systemuserinterface.md) — Constants that describe the capture device configuration user interfaces.
