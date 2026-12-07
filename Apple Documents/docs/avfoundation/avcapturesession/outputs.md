---
title: "outputs"
path: /documentation/avfoundation/avcapturesession/outputs
url: https://developer.apple.com/documentation/avfoundation/avcapturesession/outputs
kind: property
module: AVFoundation
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 14.0+, macOS 10.7+, tvOS 17.0+, visionOS 1.0+"
---

# outputs

*Instance Property*

The output destinations to which a captures session sends its data.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 14.0+, macOS 10.7+, tvOS 17.0+, visionOS 1.0+

```swift
var outputs: [AVCaptureOutput] { get }
```

## Discussion

You add new outputs to a capture session by calling its [`addOutput(_:)`](addoutput(__)~49346f.md) method.

## See Also

### Configuring outputs

- [`canAddOutput(_:)`](canaddoutput(__)~e1ac3a.md) — Determines whether you can add an output to a session.
- [`addOutput(_:)`](addoutput(__)~49346f.md) — Adds an output to the capture session.
- [`removeOutput(_:)`](removeoutput(__)~405970.md) — Removes an output from a capture session.
