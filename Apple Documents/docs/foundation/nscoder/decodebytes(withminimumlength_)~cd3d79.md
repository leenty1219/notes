---
title: "decodeBytes(withMinimumLength:)"
path: /documentation/foundation/nscoder/decodebytes(withminimumlength:)
url: https://developer.apple.com/documentation/foundation/nscoder/decodebytes(withminimumlength:)
kind: method
module: Foundation
platforms: "iOS 18.4+, iPadOS 18.4+, Mac Catalyst 18.4+, macOS 15.4+, tvOS 18.4+, visionOS 2.4+, watchOS 11.4+"
---

# decodeBytes(withMinimumLength:)

*Instance Method*

Decode bytes from the decoder. The length of the bytes must be greater than or equal to the `length` parameter. If the result exists, but is of insufficient length, then the decoder uses `failWithError` to fail the entire decode operation. The result of that is configurable on a per-NSCoder basis using `NSDecodingFailurePolicy`.

**Availability:** iOS 18.4+, iPadOS 18.4+, Mac Catalyst 18.4+, macOS 15.4+, tvOS 18.4+, visionOS 2.4+, watchOS 11.4+

```swift
func decodeBytes(withMinimumLength length: Int) -> UnsafeMutableRawPointer?
```
