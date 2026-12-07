---
title: "enumerateBytes(_:)"
path: /documentation/dispatch/dispatchdata/enumeratebytes(_:)
url: https://developer.apple.com/documentation/dispatch/dispatchdata/enumeratebytes(_:)
kind: method
module: Dispatch
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS, Swift 4.2+"
---

# enumerateBytes(_:)

*Instance Method*

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS, Swift 4.2+

```swift
func enumerateBytes(_ block: (UnsafeBufferPointer<UInt8>, Int, inout Bool) -> Void)
```

## See Also

### Iterating Over the Buffer Contents

- [`makeIterator()`](makeiterator().md)
