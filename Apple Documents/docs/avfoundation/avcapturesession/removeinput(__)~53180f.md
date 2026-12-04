---
title: "removeInput(_:)"
path: /documentation/avfoundation/avcapturesession/removeinput(_:)
url: https://developer.apple.com/documentation/avfoundation/avcapturesession/removeinput(_:)
kind: method
module: AVFoundation
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 14.0+, macOS 10.7+, tvOS 17.0+, visionOS 1.0+"
---

# removeInput(_:)

*Instance Method*

Removes an input from the session.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 14.0+, macOS 10.7+, tvOS 17.0+, visionOS 1.0+

```swift
func removeInput(_ input: AVCaptureInput)
```

## Parameters

- `input`: An input to remove from the capture session.

## Discussion

You can invoke this method while the session is running.

## See Also

### Configuring inputs

- [`inputs`](inputs.md) — The inputs that provide media data to a capture session.
- [`canAddInput(_:)`](canaddinput(__)~f3353a.md) — Determines whether you can add an input to a session.
- [`addInput(_:)`](addinput(__)~0334e7.md) — Adds a capture input to the session.
