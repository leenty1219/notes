---
title: "addInput(_:)"
path: /documentation/avfoundation/avcapturesession/addinput(_:)
url: https://developer.apple.com/documentation/avfoundation/avcapturesession/addinput(_:)
kind: method
module: AVFoundation
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 14.0+, macOS 10.7+, tvOS 17.0+, visionOS 1.0+"
---

# addInput(_:)

*Instance Method*

Adds a capture input to the session.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 14.0+, macOS 10.7+, tvOS 17.0+, visionOS 1.0+

```swift
func addInput(_ input: AVCaptureInput)
```

## Parameters

- `input`: An input to add to the session.

## Discussion

It’s only valid to call this method if [`canAddInput(_:)`](canaddinput(__)~f3353a.md) returns [`true`](../../swift/true.md).

You can invoke this method while the session is running.

## See Also

### Configuring inputs

- [`inputs`](inputs.md) — The inputs that provide media data to a capture session.
- [`canAddInput(_:)`](canaddinput(__)~f3353a.md) — Determines whether you can add an input to a session.
- [`removeInput(_:)`](removeinput(__)~53180f.md) — Removes an input from the session.
