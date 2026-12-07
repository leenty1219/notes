---
title: "CFBundleGetFunctionPointersForNames(_:_:_:)"
path: /documentation/corefoundation/cfbundlegetfunctionpointersfornames(_:_:_:)
url: https://developer.apple.com/documentation/corefoundation/cfbundlegetfunctionpointersfornames(_:_:_:)
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFBundleGetFunctionPointersForNames(_:_:_:)

*Function*

Constructs a function table containing pointers to all of the functions found in a bundle’s main executable code.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFBundleGetFunctionPointersForNames(_ bundle: CFBundle!, _ functionNames: CFArray!, _ ftbl: UnsafeMutablePointer<UnsafeMutableRawPointer?>!)
```

## Parameters

- `bundle`: The bundle to examine.
- `functionNames`: A CFArray object containing a list of the function names to locate.
- `ftbl`: A C array into which this function stores the function pointers for the symbols specified in `functionNames`. The array contains `NULL` for any names in `functionNames` that cannot be found.

## Discussion

Calling this function causes the bundle’s code to be loaded if necessary.

## See Also

### Managing Executable Code

- [`CFBundleGetDataPointerForName(_:_:)`](cfbundlegetdatapointerforname(____)~6ee235.md) — Returns a data pointer to a symbol of the given name.
- [`CFBundleGetDataPointersForNames(_:_:_:)`](cfbundlegetdatapointersfornames(______)~ae2fe6.md) — Returns a C array of data pointer to symbols of the given names.
- [`CFBundleGetFunctionPointerForName(_:_:)`](cfbundlegetfunctionpointerforname(____)~ec446e.md) — Returns a pointer to a function in a bundle’s executable code using the function name as the search key.
- [`CFBundleGetPlugIn(_:)`](cfbundlegetplugin(__)~ed3150.md) — Returns a bundle’s plug-in.
