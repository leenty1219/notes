---
title: "CFBundleGetAllBundles()"
path: /documentation/corefoundation/cfbundlegetallbundles()
url: https://developer.apple.com/documentation/corefoundation/cfbundlegetallbundles()
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFBundleGetAllBundles()

*Function*

Returns an array containing all of the bundles currently open in the application.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFBundleGetAllBundles() -> CFArray!
```

## Return Value

A CFArray object containing CFBundle objects for each open bundle in the application. Ownership follows the [The Get Rule](https://developer.apple.com/library/archive/documentation/CoreFoundation/Conceptual/CFMemoryMgmt/Concepts/Ownership.html#//apple_ref/doc/uid/20001148-SW1).

## Discussion

This function is potentially expensive and not thread-safe. It’s best used for debugging or other diagnostics purposes rather than as part of the main execution path of production code.

## See Also

### Creating and Accessing Bundles

- [`CFBundleCreate(_:_:)`](cfbundlecreate(____)~89d9b8.md) — Creates a CFBundle object.
- [`CFBundleCreateBundlesFromDirectory(_:_:_:)`](cfbundlecreatebundlesfromdirectory(______)~519701.md) — Searches a directory and constructs an array of CFBundle objects from all valid bundles in the specified directory.
- [`CFBundleGetBundleWithIdentifier(_:)`](cfbundlegetbundlewithidentifier(__)~9f2035.md) — Locate a bundle given its program-defined identifier.
- [`CFBundleGetMainBundle()`](cfbundlegetmainbundle().md) — Returns an application’s main bundle.
