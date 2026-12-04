---
title: "CFShow(_:)"
path: /documentation/corefoundation/cfshow(_:)
url: https://developer.apple.com/documentation/corefoundation/cfshow(_:)
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFShow(_:)

*Function*

Prints a description of a Core Foundation object to stderr.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFShow(_ obj: CFTypeRef!)
```

## Parameters

- `obj`: A Core Foundation object derived from CFType. If `obj` is not a Core Foundation object, an assertion is raised.

## Discussion

The output is printed to the standard I/O standard error (stderr).

This function is useful as a debugging aid for Core Foundation objects. Because these objects are based on opaque types, it is difficult to examine their contents directly. However, the opaque types implement `description` function callbacks that return descriptions of their objects. This function invokes these callbacks.

### Special Considerations

You can use `CFShow` in one of two general ways. If your debugger supports function calls (such as `gdb` does), call `CFShow` in the debugger:

```objc
(gdb) call (void) CFShow(string)
Hello World
```

You can also incorporate calls to `CFShow` in a test version of your code to print out “snapshots” of Core Foundation objects to the console.

## See Also

### Miscellaneous Functions

- [`CFCopyDescription(_:)`](cfcopydescription(__)~99a32c.md) — Returns a textual description of a Core Foundation object.
- [`CFCopyTypeIDDescription(_:)`](cfcopytypeiddescription(__)~7003f3.md) — Returns a textual description of a Core Foundation type, as identified by its type ID, which can be used when debugging.
- [`CFGetTypeID(_:)`](cfgettypeid(__)~c919b5.md) — Returns the unique identifier of an opaque type to which a Core Foundation object belongs.
