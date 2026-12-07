---
title: "inputs"
path: /documentation/avfoundation/avcapturesession/inputs
url: https://developer.apple.com/documentation/avfoundation/avcapturesession/inputs
kind: property
module: AVFoundation
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 14.0+, macOS 10.7+, tvOS 17.0+, visionOS 1.0+"
---

# inputs

*Instance Property*

The inputs that provide media data to a capture session.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 14.0+, macOS 10.7+, tvOS 17.0+, visionOS 1.0+

```swift
var inputs: [AVCaptureInput] { get }
```

## Discussion

You add new inputs to a capture session by callings its [`addInput(_:)`](addinput(__)~0334e7.md) method.

## See Also

### Configuring inputs

- [`canAddInput(_:)`](canaddinput(__)~f3353a.md) — Determines whether you can add an input to a session.
- [`addInput(_:)`](addinput(__)~0334e7.md) — Adds a capture input to the session.
- [`removeInput(_:)`](removeinput(__)~53180f.md) — Removes an input from the session.
