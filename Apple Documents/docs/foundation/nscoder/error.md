---
title: "error"
path: /documentation/foundation/nscoder/error
url: https://developer.apple.com/documentation/foundation/nscoder/error
kind: property
module: Foundation
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# error

*Instance Property*

An error in the top-level encode.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var error: (any Error)? { get }
```

## Discussion

The meaning of this property depends on the setting of the [`decodingFailurePolicy`](decodingfailurepolicy-swift.property.md) property. For [`NSCoder.DecodingFailurePolicy.raiseException`](decodingfailurepolicy-swift.enum/raiseexception.md), this property is always `nil`. For [`NSCoder.DecodingFailurePolicy.setErrorAndReturn`](decodingfailurepolicy-swift.enum/seterrorandreturn.md), a non-`nil` value represents the first error encountered while decoding the archive.

## See Also

### Managing Decode Errors

- [`failWithError(_:)`](failwitherror(__)~80b2a6.md) — Signals to this coder that the decode operation has failed.
