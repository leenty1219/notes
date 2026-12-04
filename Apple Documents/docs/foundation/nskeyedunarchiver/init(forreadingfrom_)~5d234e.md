---
title: "init(forReadingFrom:)"
path: /documentation/foundation/nskeyedunarchiver/init(forreadingfrom:)
url: https://developer.apple.com/documentation/foundation/nskeyedunarchiver/init(forreadingfrom:)
kind: init
module: Foundation
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+, watchOS 4.0+"
---

# init(forReadingFrom:)

*Initializer*

Initializes an archiver to decode data from the specified location.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+, watchOS 4.0+

```swift
init(forReadingFrom data: Data) throws
```

## Parameters

- `data`: An archive previously encoded by [`NSKeyedArchiver`](../nskeyedarchiver.md).

## Discussion

This initializer enables [`requiresSecureCoding`](requiressecurecoding.md) by default, and sets the [`decodingFailurePolicy`](decodingfailurepolicy.md) to [`NSCoder.DecodingFailurePolicy.setErrorAndReturn`](../nscoder/decodingfailurepolicy-swift.enum/seterrorandreturn.md).

Call [`finishDecoding()`](finishdecoding().md) when you finish decoding data

This method throws an error if `data` isn’t a valid keyed archive.

> **Important**
>
>  If you are adapting existing code to use this initializer, make sure you have adopted [`NSSecureCoding`](../nssecurecoding.md) in the types you decode. If any call to a `decode`-prefixed method fails, the default [`decodingFailurePolicy`](decodingfailurepolicy.md) sets the [`error`](../nscoder/error.md) rather than throwing an exception. In this case, the current and all subsequent decode calls return `0` or `nil`.

## See Also

### Creating a Keyed Unarchiver

- [`init()`](init().md) — Initializes an archiver to decode data. *(deprecated)*
- [`init(forReadingWith:)`](init(forreadingwith_)~5bd537.md) — Initializes an archiver to decode data from the specified location. *(deprecated)*
