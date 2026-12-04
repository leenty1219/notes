---
title: "CFBagGetTypeID()"
path: /documentation/corefoundation/cfbaggettypeid()
url: https://developer.apple.com/documentation/corefoundation/cfbaggettypeid()
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFBagGetTypeID()

*Function*

Returns the type identifier for the CFBag opaque type.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFBagGetTypeID() -> CFTypeID
```

## Return Value

The type identifier for the CFBag opaque type.

## Discussion

CFMutableBag objects have the same type identifier as CFBag objects.
