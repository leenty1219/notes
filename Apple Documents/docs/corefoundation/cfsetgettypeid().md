---
title: "CFSetGetTypeID()"
path: /documentation/corefoundation/cfsetgettypeid()
url: https://developer.apple.com/documentation/corefoundation/cfsetgettypeid()
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFSetGetTypeID()

*Function*

Returns the type identifier for the CFSet type.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFSetGetTypeID() -> CFTypeID
```

## Return Value

The type identifier for the CFSet type.

## Discussion

CFMutableSet has the same type identifier as CFSet.
