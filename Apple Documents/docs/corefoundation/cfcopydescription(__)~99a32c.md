---
title: "CFCopyDescription(_:)"
path: /documentation/corefoundation/cfcopydescription(_:)
url: https://developer.apple.com/documentation/corefoundation/cfcopydescription(_:)
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFCopyDescription(_:)

*Function*

Returns a textual description of a Core Foundation object.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFCopyDescription(_ cf: CFTypeRef!) -> CFString!
```

## Parameters

- `cf`: The CFType object (a generic reference of type [`CFTypeRef`](cftyperef.md)) from which to derive a description.

## Return Value

A string that contains a description of `cf`. Ownership follows the [The Create Rule](https://developer.apple.com/library/archive/documentation/CoreFoundation/Conceptual/CFMemoryMgmt/Concepts/Ownership.html#//apple_ref/doc/uid/20001148-103029).

## Discussion

The nature of the description differs by object. For example, a description of a CFArray object would include descriptions of each of the elements in the collection.

You can use this function for debugging Core Foundation objects in your code. Note, however, that the description for a given object may be different in different releases of the operating system. Do *not*  create dependencies in your code on the content or format of the information returned by this function.

## See Also

### Miscellaneous Functions

- [`CFCopyTypeIDDescription(_:)`](cfcopytypeiddescription(__)~7003f3.md) — Returns a textual description of a Core Foundation type, as identified by its type ID, which can be used when debugging.
- [`CFGetTypeID(_:)`](cfgettypeid(__)~c919b5.md) — Returns the unique identifier of an opaque type to which a Core Foundation object belongs.
- [`CFShow(_:)`](cfshow(__)~ea56a6.md) — Prints a description of a Core Foundation object to stderr.
