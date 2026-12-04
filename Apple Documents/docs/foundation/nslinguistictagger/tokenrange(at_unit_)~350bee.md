---
title: "tokenRange(at:unit:)"
path: /documentation/foundation/nslinguistictagger/tokenrange(at:unit:)
url: https://developer.apple.com/documentation/foundation/nslinguistictagger/tokenrange(at:unit:)
kind: method
module: Foundation
platforms: "iOS 11.0+ (deprecated 27.2), iPadOS 11.0+ (deprecated 27.2), Mac Catalyst 13.1+ (deprecated 27.2), macOS 10.13+ (deprecated 27.2), tvOS 11.0+ (deprecated 27.2), visionOS 1.0+ (deprecated 27.2), watchOS 4.0+ (deprecated 27.2)"
---

# tokenRange(at:unit:)

*Instance Method*

Returns the range of the linguistic unit containing the specified character index.

**Availability:** iOS 11.0+ (deprecated 27.2), iPadOS 11.0+ (deprecated 27.2), Mac Catalyst 13.1+ (deprecated 27.2), macOS 10.13+ (deprecated 27.2), tvOS 11.0+ (deprecated 27.2), visionOS 1.0+ (deprecated 27.2), watchOS 4.0+ (deprecated 27.2)

```swift
func tokenRange(at charIndex: Int, unit: NSLinguisticTaggerUnit) -> NSRange
```

## Parameters

- `charIndex`: The character index to begin examination.
- `unit`: The linguistic unit. For possible values, see [`NSLinguisticTaggerUnit`](../nslinguistictaggerunit.md).

## Return Value

The range of the substring for the linguistic unit.

## See Also

### Determining the Range of a Unit Token

- [`sentenceRange(for:)`](sentencerange(for_)~7c5eb8.md) — Returns the range of a sentence containing the specified range. *(deprecated)*
