---
title: "CFBundlePreflightExecutable(_:_:)"
path: /documentation/corefoundation/cfbundlepreflightexecutable(_:_:)
url: https://developer.apple.com/documentation/corefoundation/cfbundlepreflightexecutable(_:_:)
kind: func
module: Core Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# CFBundlePreflightExecutable(_:_:)

*Function*

Returns a Boolean value that indicates whether a given bundle is loaded or appears to be loadable.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func CFBundlePreflightExecutable(_ bundle: CFBundle!, _ error: UnsafeMutablePointer<Unmanaged<CFError>?>!) -> Bool
```

## Parameters

- `bundle`: The bundle to examine.
- `error`: Upon return, if an error occurs contains a CFError that describes the problem. Ownership follows the [The Create Rule](https://developer.apple.com/library/archive/documentation/CoreFoundation/Conceptual/CFMemoryMgmt/Concepts/Ownership.html#//apple_ref/doc/uid/20001148-103029).

## Return Value

`true` if `bundle` is loaded or upon inspection appears to be loadable, otherwise `false`.

## Discussion

If this function returns true, this does not mean that the bundle is definitively loadable, since it may fail to load due to link errors or other problems not readily detectable.

## See Also

### Loading and Unloading a Bundle

- [`CFBundleIsExecutableLoaded(_:)`](cfbundleisexecutableloaded(__)~8529c3.md) — Obtains information about the load status for a bundle’s main executable.
- [`CFBundleLoadExecutable(_:)`](cfbundleloadexecutable(__)~c3eee0.md) — Loads a bundle’s main executable code into memory and dynamically links it into the running application.
- [`CFBundleLoadExecutableAndReturnError(_:_:)`](cfbundleloadexecutableandreturnerror(____)~c4a5ac.md) — Returns a Boolean value that indicates whether a given bundle is loaded, attempting to load it if necessary.
- [`CFBundleUnloadExecutable(_:)`](cfbundleunloadexecutable(__)~862c00.md) — Unloads the main executable for the specified bundle.
