---
title: "CFBundleGetDataPointersForNames(_:_:_:)"
path: /documentation/corefoundation/cfbundlegetdatapointersfornames(_:_:_:)
url: https://developer.apple.com/documentation/corefoundation/cfbundlegetdatapointersfornames(_:_:_:)
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFBundleGetDataPointersForNames(_:_:_:)

*Function*

Returns a C array of data pointer to symbols of the given names.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFBundleGetDataPointersForNames(_ bundle: CFBundle!, _ symbolNames: CFArray!, _ stbl: UnsafeMutablePointer<UnsafeMutableRawPointer?>!)
```

## Parameters

- `bundle`: The bundle to examine.
- `symbolNames`: A CFArray object containing CFString objects representing the symbol names to search for.
- `stbl`: A C array into which this function stores the data pointers for the symbols specified in `symbolNames`. The array contains `NULL` for any names in `symbolNames` that cannot be found.

## See Also

### Managing Executable Code

- [`CFBundleGetDataPointerForName(_:_:)`](cfbundlegetdatapointerforname(____)~6ee235.md) — Returns a data pointer to a symbol of the given name.
- [`CFBundleGetFunctionPointerForName(_:_:)`](cfbundlegetfunctionpointerforname(____)~ec446e.md) — Returns a pointer to a function in a bundle’s executable code using the function name as the search key.
- [`CFBundleGetFunctionPointersForNames(_:_:_:)`](cfbundlegetfunctionpointersfornames(______)~a14667.md) — Constructs a function table containing pointers to all of the functions found in a bundle’s main executable code.
- [`CFBundleGetPlugIn(_:)`](cfbundlegetplugin(__)~ed3150.md) — Returns a bundle’s plug-in.
