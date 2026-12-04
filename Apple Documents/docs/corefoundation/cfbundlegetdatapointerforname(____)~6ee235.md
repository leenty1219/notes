---
title: "CFBundleGetDataPointerForName(_:_:)"
path: /documentation/corefoundation/cfbundlegetdatapointerforname(_:_:)
url: https://developer.apple.com/documentation/corefoundation/cfbundlegetdatapointerforname(_:_:)
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFBundleGetDataPointerForName(_:_:)

*Function*

Returns a data pointer to a symbol of the given name.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFBundleGetDataPointerForName(_ bundle: CFBundle!, _ symbolName: CFString!) -> UnsafeMutableRawPointer!
```

## Parameters

- `bundle`: The bundle to examine.
- `symbolName`: The name of the symbol you are searching for.

## Return Value

A data pointer to a symbol named `symbolName` in `bundle`, or `NULL` if `symbolName` cannot be found. Ownership follows the [The Get Rule](https://developer.apple.com/library/archive/documentation/CoreFoundation/Conceptual/CFMemoryMgmt/Concepts/Ownership.html#//apple_ref/doc/uid/20001148-SW1).

## See Also

### Managing Executable Code

- [`CFBundleGetDataPointersForNames(_:_:_:)`](cfbundlegetdatapointersfornames(______)~ae2fe6.md) — Returns a C array of data pointer to symbols of the given names.
- [`CFBundleGetFunctionPointerForName(_:_:)`](cfbundlegetfunctionpointerforname(____)~ec446e.md) — Returns a pointer to a function in a bundle’s executable code using the function name as the search key.
- [`CFBundleGetFunctionPointersForNames(_:_:_:)`](cfbundlegetfunctionpointersfornames(______)~a14667.md) — Constructs a function table containing pointers to all of the functions found in a bundle’s main executable code.
- [`CFBundleGetPlugIn(_:)`](cfbundlegetplugin(__)~ed3150.md) — Returns a bundle’s plug-in.
