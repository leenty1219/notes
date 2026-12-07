---
title: "CFBundleGetFunctionPointerForName(_:_:)"
path: /documentation/corefoundation/cfbundlegetfunctionpointerforname(_:_:)
url: https://developer.apple.com/documentation/corefoundation/cfbundlegetfunctionpointerforname(_:_:)
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFBundleGetFunctionPointerForName(_:_:)

*Function*

Returns a pointer to a function in a bundle’s executable code using the function name as the search key.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFBundleGetFunctionPointerForName(_ bundle: CFBundle!, _ functionName: CFString!) -> UnsafeMutableRawPointer!
```

## Parameters

- `bundle`: The bundle to examine.
- `functionName`: The name of the function to locate.

## Return Value

A pointer to a function in a `bundle`’s executable code, or `NULL` if `functionName` cannot be found. Ownership follows the [The Get Rule](https://developer.apple.com/library/archive/documentation/CoreFoundation/Conceptual/CFMemoryMgmt/Concepts/Ownership.html#//apple_ref/doc/uid/20001148-SW1).

## Discussion

Calling this function will cause the bundle’s code to be loaded if necessary.

## See Also

### Managing Executable Code

- [`CFBundleGetDataPointerForName(_:_:)`](cfbundlegetdatapointerforname(____)~6ee235.md) — Returns a data pointer to a symbol of the given name.
- [`CFBundleGetDataPointersForNames(_:_:_:)`](cfbundlegetdatapointersfornames(______)~ae2fe6.md) — Returns a C array of data pointer to symbols of the given names.
- [`CFBundleGetFunctionPointersForNames(_:_:_:)`](cfbundlegetfunctionpointersfornames(______)~a14667.md) — Constructs a function table containing pointers to all of the functions found in a bundle’s main executable code.
- [`CFBundleGetPlugIn(_:)`](cfbundlegetplugin(__)~ed3150.md) — Returns a bundle’s plug-in.
