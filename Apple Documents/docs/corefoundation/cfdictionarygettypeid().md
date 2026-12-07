---
title: "CFDictionaryGetTypeID()"
path: /documentation/corefoundation/cfdictionarygettypeid()
url: https://developer.apple.com/documentation/corefoundation/cfdictionarygettypeid()
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFDictionaryGetTypeID()

*Function*

Returns the type identifier for the CFDictionary opaque type.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFDictionaryGetTypeID() -> CFTypeID
```

## Return Value

The type identifier for the CFDictionary opaque type.

## Discussion

CFMutableDictionary objects have the same type identifier as CFDictionary objects.
