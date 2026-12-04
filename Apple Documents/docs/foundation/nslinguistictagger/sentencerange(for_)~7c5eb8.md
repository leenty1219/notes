---
title: "sentenceRange(for:)"
path: /documentation/foundation/nslinguistictagger/sentencerange(for:)
url: https://developer.apple.com/documentation/foundation/nslinguistictagger/sentencerange(for:)
kind: method
module: Foundation
platforms: "iOS 5.0+ (deprecated 27.2), iPadOS 5.0+ (deprecated 27.2), Mac Catalyst 13.1+ (deprecated 27.2), macOS 10.7+ (deprecated 27.2), tvOS 9.0+ (deprecated 27.2), visionOS 1.0+ (deprecated 27.2), watchOS 2.0+ (deprecated 27.2)"
---

# sentenceRange(for:)

*Instance Method*

Returns the range of a sentence containing the specified range.

**Availability:** iOS 5.0+ (deprecated 27.2), iPadOS 5.0+ (deprecated 27.2), Mac Catalyst 13.1+ (deprecated 27.2), macOS 10.7+ (deprecated 27.2), tvOS 9.0+ (deprecated 27.2), visionOS 1.0+ (deprecated 27.2), watchOS 2.0+ (deprecated 27.2)

```swift
func sentenceRange(for range: NSRange) -> NSRange
```

## Parameters

- `range`: The character range.

## Return Value

Returns the range of the sentence.

## Discussion

This is a convenience method for calling [`tokenRange(at:unit:)`](tokenrange(at_unit_)~350bee.md), passing the [`NSLinguisticTaggerUnit.sentence`](../nslinguistictaggerunit/sentence.md) unit and the first position of the provided range.

## See Also

### Determining the Range of a Unit Token

- [`tokenRange(at:unit:)`](tokenrange(at_unit_)~350bee.md) — Returns the range of the linguistic unit containing the specified character index. *(deprecated)*
