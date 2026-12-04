---
title: "textUnfilteredTypes"
path: /documentation/foundation/nsattributedstring/textunfilteredtypes
url: https://developer.apple.com/documentation/foundation/nsattributedstring/textunfilteredtypes
kind: property
module: Foundation
platforms: "macOS 10.5+"
---

# textUnfilteredTypes

*Type Property*

An array of UTI strings that identify the file types that attributed strings support directly.

**Availability:** macOS 10.5+

```swift
class var textUnfilteredTypes: [String] { get }
```

## Return Value

An array of `NSString` objects, each of which contains a UTI identifying a supported file type.

## Discussion

The returned list includes UTI strings only for those file types that are supported directly by the receiver. It does not include types that are supported through user-installed filter services. You can use the returned UTI strings with any method that supports UTIs.

## See Also

### Getting the supported text-file formats

- [`prefersRTFD(in:)`](prefersrtfd(in_)~eda6d8.md) — Returns a Boolean value that indicates whether the specified range of text prefers RTFD formatting.
- [`textTypes`](texttypes.md) — An array of UTI strings that identify the file types that attributed strings support, either directly or through a user-installed filter service.
