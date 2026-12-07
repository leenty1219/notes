---
title: "CFArrayGetTypeID()"
path: /documentation/corefoundation/cfarraygettypeid()
url: https://developer.apple.com/documentation/corefoundation/cfarraygettypeid()
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFArrayGetTypeID()

*Function*

Returns the type identifier for the CFArray opaque type.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFArrayGetTypeID() -> CFTypeID
```

## Return Value

The type identifier for the CFArray opaque type.

## Discussion

CFMutableArray objects have the same type identifier as CFArray objects.
