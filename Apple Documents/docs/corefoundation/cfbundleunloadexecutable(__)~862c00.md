---
title: "CFBundleUnloadExecutable(_:)"
path: /documentation/corefoundation/cfbundleunloadexecutable(_:)
url: https://developer.apple.com/documentation/corefoundation/cfbundleunloadexecutable(_:)
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFBundleUnloadExecutable(_:)

*Function*

Unloads the main executable for the specified bundle.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFBundleUnloadExecutable(_ bundle: CFBundle!)
```

## Parameters

- `bundle`: The bundle whose main executable you want to unload.

## Discussion

You should typically try to avoid using this function, but instead use [`CFBundleGetFunctionPointerForName(_:_:)`](cfbundlegetfunctionpointerforname(____)~ec446e.md) and related functions since these make management of the bundle easier (when the last reference to the CFBundle object is released, and it is finally deallocated, then the code will be unloaded if it is still loaded, and if the executable is of a type that supports unloading).

## See Also

### Loading and Unloading a Bundle

- [`CFBundleIsExecutableLoaded(_:)`](cfbundleisexecutableloaded(__)~8529c3.md) — Obtains information about the load status for a bundle’s main executable.
- [`CFBundlePreflightExecutable(_:_:)`](cfbundlepreflightexecutable(____)~42cfff.md) — Returns a Boolean value that indicates whether a given bundle is loaded or appears to be loadable.
- [`CFBundleLoadExecutable(_:)`](cfbundleloadexecutable(__)~c3eee0.md) — Loads a bundle’s main executable code into memory and dynamically links it into the running application.
- [`CFBundleLoadExecutableAndReturnError(_:_:)`](cfbundleloadexecutableandreturnerror(____)~c4a5ac.md) — Returns a Boolean value that indicates whether a given bundle is loaded, attempting to load it if necessary.
