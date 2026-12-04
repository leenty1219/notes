---
title: "CFBitVectorGetTypeID()"
path: /documentation/corefoundation/cfbitvectorgettypeid()
url: https://developer.apple.com/documentation/corefoundation/cfbitvectorgettypeid()
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFBitVectorGetTypeID()

*Function*

Returns the type identifier for the CFBitVector opaque type.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFBitVectorGetTypeID() -> CFTypeID
```

## Return Value

The type identifier for the CFBitVector opaque type.

## Discussion

CFMutableBitVector objects have the same type identifier as CFBitVector objects.
