---
title: "addOutput(_:)"
path: /documentation/avfoundation/avcapturesession/addoutput(_:)
url: https://developer.apple.com/documentation/avfoundation/avcapturesession/addoutput(_:)
kind: method
module: AVFoundation
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 14.0+, macOS 10.7+, tvOS 17.0+, visionOS 1.0+"
---

# addOutput(_:)

*Instance Method*

Adds an output to the capture session.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 14.0+, macOS 10.7+, tvOS 17.0+, visionOS 1.0+

```swift
func addOutput(_ output: AVCaptureOutput)
```

## Parameters

- `output`: An output to add to the session.

## Discussion

You can only add an output to a session using this method if [`canAddOutput(_:)`](canaddoutput(__)~e1ac3a.md) returns [`true`](../../swift/true.md).

You can invoke this method while the session is running.

## See Also

### Configuring outputs

- [`outputs`](outputs.md) — The output destinations to which a captures session sends its data.
- [`canAddOutput(_:)`](canaddoutput(__)~e1ac3a.md) — Determines whether you can add an output to a session.
- [`removeOutput(_:)`](removeoutput(__)~405970.md) — Removes an output from a capture session.
