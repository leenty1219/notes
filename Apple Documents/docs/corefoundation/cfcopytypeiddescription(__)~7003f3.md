---
title: "CFCopyTypeIDDescription(_:)"
path: /documentation/corefoundation/cfcopytypeiddescription(_:)
url: https://developer.apple.com/documentation/corefoundation/cfcopytypeiddescription(_:)
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFCopyTypeIDDescription(_:)

*Function*

Returns a textual description of a Core Foundation type, as identified by its type ID, which can be used when debugging.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFCopyTypeIDDescription(_ type_id: CFTypeID) -> CFString!
```

## Parameters

- `type_id`: An integer of type [`CFTypeID`](cftypeid.md) that uniquely identifies a Core Foundation opaque type.

## Return Value

A string containing a type description. Ownership follows the [The Create Rule](https://developer.apple.com/library/archive/documentation/CoreFoundation/Conceptual/CFMemoryMgmt/Concepts/Ownership.html#//apple_ref/doc/uid/20001148-103029).

## Discussion

You can use this function for debugging Core Foundation objects in your code. Note, however, that the description for a given object may be different in different releases of the operating system. Do *not*  create dependencies in your code on the content or format of the information returned by this function.

## See Also

### Miscellaneous Functions

- [`CFCopyDescription(_:)`](cfcopydescription(__)~99a32c.md) — Returns a textual description of a Core Foundation object.
- [`CFGetTypeID(_:)`](cfgettypeid(__)~c919b5.md) — Returns the unique identifier of an opaque type to which a Core Foundation object belongs.
- [`CFShow(_:)`](cfshow(__)~ea56a6.md) — Prints a description of a Core Foundation object to stderr.
