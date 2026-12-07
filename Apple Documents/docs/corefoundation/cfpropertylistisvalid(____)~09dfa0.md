---
title: "CFPropertyListIsValid(_:_:)"
path: /documentation/corefoundation/cfpropertylistisvalid(_:_:)
url: https://developer.apple.com/documentation/corefoundation/cfpropertylistisvalid(_:_:)
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFPropertyListIsValid(_:_:)

*Function*

Determines if a property list is valid.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFPropertyListIsValid(_ plist: CFPropertyList!, _ format: CFPropertyListFormat) -> Bool
```

## Parameters

- `plist`: The property list to validate.
- `format`: A constant that specifies the allowable format of `plist`. See [`CFPropertyListFormat`](cfpropertylistformat.md) for possible values.

## Return Value

`true` if the object graph rooted at `plist` is a valid property list graph—that is, the property list contains no cycles, only contains property list objects, and all dictionary keys are strings; otherwise `false`.

## Discussion

The debugging library version of this function prints out some useful messages.
