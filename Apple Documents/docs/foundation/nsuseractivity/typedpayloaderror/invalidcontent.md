---
title: "NSUserActivity.TypedPayloadError.invalidContent"
path: /documentation/foundation/nsuseractivity/typedpayloaderror/invalidcontent
url: https://developer.apple.com/documentation/foundation/nsuseractivity/typedpayloaderror/invalidcontent
kind: case
module: Foundation
platforms: "iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 11.0+, tvOS 14.0+, visionOS 1.0+, watchOS 7.0+"
---

# NSUserActivity.TypedPayloadError.invalidContent

*Case*

A decoding error that indicates that the user info dictionary is empty or invalid.

**Availability:** iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 11.0+, tvOS 14.0+, visionOS 1.0+, watchOS 7.0+

```swift
case invalidContent
```

## Discussion

The [`typedPayload(_:)`](../typedpayload(__)~a3e3d1.md) method throws this error.

## See Also

### Typed payload errors

- [`NSUserActivity.TypedPayloadError.encodingError`](encodingerror.md) — An encoding error that indicates that the content failed to encode into a valid dictionary.
