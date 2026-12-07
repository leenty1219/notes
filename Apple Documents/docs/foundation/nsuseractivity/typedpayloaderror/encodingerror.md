---
title: "NSUserActivity.TypedPayloadError.encodingError"
path: /documentation/foundation/nsuseractivity/typedpayloaderror/encodingerror
url: https://developer.apple.com/documentation/foundation/nsuseractivity/typedpayloaderror/encodingerror
kind: case
module: Foundation
platforms: "iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 11.0+, tvOS 14.0+, visionOS 1.0+, watchOS 7.0+"
---

# NSUserActivity.TypedPayloadError.encodingError

*Case*

An encoding error that indicates that the content failed to encode into a valid dictionary.

**Availability:** iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 11.0+, tvOS 14.0+, visionOS 1.0+, watchOS 7.0+

```swift
case encodingError
```

## Discussion

The [`setTypedPayload(_:)`](../settypedpayload(__)~e7d9f3.md) method throws this error.

## See Also

### Typed payload errors

- [`NSUserActivity.TypedPayloadError.invalidContent`](invalidcontent.md) — A decoding error that indicates that the user info dictionary is empty or invalid.
