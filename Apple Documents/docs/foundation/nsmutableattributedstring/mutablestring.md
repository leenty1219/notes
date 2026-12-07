---
title: "mutableString"
path: /documentation/foundation/nsmutableattributedstring/mutablestring
url: https://developer.apple.com/documentation/foundation/nsmutableattributedstring/mutablestring
kind: property
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# mutableString

*Instance Property*

The character contents of the receiver as a mutable string object.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var mutableString: NSMutableString { get }
```

## Return Value

The mutable string object.

## Discussion

The receiver tracks changes to this string and keeps its attribute mappings up to date.

## See Also

### Related Documentation

- [Attributed String Programming Guide](https://developer.apple.com/library/archive/documentation/Cocoa/Conceptual/AttributedStrings/AttributedStrings.html#//apple_ref/doc/uid/10000036i)
