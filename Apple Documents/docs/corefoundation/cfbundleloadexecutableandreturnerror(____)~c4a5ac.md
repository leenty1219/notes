---
title: "CFBundleLoadExecutableAndReturnError(_:_:)"
path: /documentation/corefoundation/cfbundleloadexecutableandreturnerror(_:_:)
url: https://developer.apple.com/documentation/corefoundation/cfbundleloadexecutableandreturnerror(_:_:)
kind: func
module: Core Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# CFBundleLoadExecutableAndReturnError(_:_:)

*Function*

Returns a Boolean value that indicates whether a given bundle is loaded, attempting to load it if necessary.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func CFBundleLoadExecutableAndReturnError(_ bundle: CFBundle!, _ error: UnsafeMutablePointer<Unmanaged<CFError>?>!) -> Bool
```

## Parameters

- `bundle`: The bundle to examine.
- `error`: Upon return, if an error occurs contains a CFError that describes the problem. Ownership follows the [The Create Rule](https://developer.apple.com/library/archive/documentation/CoreFoundation/Conceptual/CFMemoryMgmt/Concepts/Ownership.html#//apple_ref/doc/uid/20001148-103029).

## Return Value

If `bundle` is already loaded, returns `true`. If `bundle` is not already loaded, attempts to load `bundle`; if that attempt succeeds returns `true`, otherwise returns `false`.

## See Also

### Loading and Unloading a Bundle

- [`CFBundleIsExecutableLoaded(_:)`](cfbundleisexecutableloaded(__)~8529c3.md) — Obtains information about the load status for a bundle’s main executable.
- [`CFBundlePreflightExecutable(_:_:)`](cfbundlepreflightexecutable(____)~42cfff.md) — Returns a Boolean value that indicates whether a given bundle is loaded or appears to be loadable.
- [`CFBundleLoadExecutable(_:)`](cfbundleloadexecutable(__)~c3eee0.md) — Loads a bundle’s main executable code into memory and dynamically links it into the running application.
- [`CFBundleUnloadExecutable(_:)`](cfbundleunloadexecutable(__)~862c00.md) — Unloads the main executable for the specified bundle.
