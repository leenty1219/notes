---
title: "canAddInput(_:)"
path: /documentation/avfoundation/avcapturesession/canaddinput(_:)
url: https://developer.apple.com/documentation/avfoundation/avcapturesession/canaddinput(_:)
kind: method
module: AVFoundation
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 14.0+, macOS 10.7+, tvOS 17.0+, visionOS 1.0+"
---

# canAddInput(_:)

*Instance Method*

Determines whether you can add an input to a session.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 14.0+, macOS 10.7+, tvOS 17.0+, visionOS 1.0+

```swift
func canAddInput(_ input: AVCaptureInput) -> Bool
```

## Parameters

- `input`: An input to add to the session.

## Return Value

[`true`](../../swift/true.md) if you can add the input to the session; otherwise, [`false`](../../swift/false.md).

## Discussion

This method returns [`false`](../../swift/false.md) if you can’t add an input to a capture session. This occurs, for example, if you attempt to add the input to a session twice, or if the input already belongs to another capture session.

## See Also

### Configuring inputs

- [`inputs`](inputs.md) — The inputs that provide media data to a capture session.
- [`addInput(_:)`](addinput(__)~0334e7.md) — Adds a capture input to the session.
- [`removeInput(_:)`](removeinput(__)~53180f.md) — Removes an input from the session.
