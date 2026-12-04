---
title: "CFGetTypeID(_:)"
path: /documentation/corefoundation/cfgettypeid(_:)
url: https://developer.apple.com/documentation/corefoundation/cfgettypeid(_:)
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFGetTypeID(_:)

*Function*

Returns the unique identifier of an opaque type to which a Core Foundation object belongs.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFGetTypeID(_ cf: CFTypeRef!) -> CFTypeID
```

## Parameters

- `cf`: The CFType object to examine.

## Return Value

A value of type [`CFTypeID`](cftypeid.md) that identifies the opaque type of `cf`.

## Discussion

This function returns a value that uniquely identifies the opaque type of any Core Foundation object. You can compare this value with the known [`CFTypeID`](cftypeid.md) identifier obtained with a “GetTypeID” function specific to a type, for example [`CFDateGetTypeID()`](cfdategettypeid().md). These values might change from release to release or platform to platform.

## See Also

### Miscellaneous Functions

- [`CFCopyDescription(_:)`](cfcopydescription(__)~99a32c.md) — Returns a textual description of a Core Foundation object.
- [`CFCopyTypeIDDescription(_:)`](cfcopytypeiddescription(__)~7003f3.md) — Returns a textual description of a Core Foundation type, as identified by its type ID, which can be used when debugging.
- [`CFShow(_:)`](cfshow(__)~ea56a6.md) — Prints a description of a Core Foundation object to stderr.
