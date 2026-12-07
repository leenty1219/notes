---
title: "CFBundleLoadExecutable(_:)"
path: /documentation/corefoundation/cfbundleloadexecutable(_:)
url: https://developer.apple.com/documentation/corefoundation/cfbundleloadexecutable(_:)
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFBundleLoadExecutable(_:)

*Function*

Loads a bundle’s main executable code into memory and dynamically links it into the running application.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFBundleLoadExecutable(_ bundle: CFBundle!) -> Bool
```

## Parameters

- `bundle`: The bundle whose main executable you want to load.

## Return Value

`true` if the executable was successfully loaded, otherwise `false`.

## Discussion

You should typically try to avoid using this function, but instead use [`CFBundleGetFunctionPointerForName(_:_:)`](cfbundlegetfunctionpointerforname(____)~ec446e.md) and related functions since these make memory management of the bundle easier.

## See Also

### Loading and Unloading a Bundle

- [`CFBundleIsExecutableLoaded(_:)`](cfbundleisexecutableloaded(__)~8529c3.md) — Obtains information about the load status for a bundle’s main executable.
- [`CFBundlePreflightExecutable(_:_:)`](cfbundlepreflightexecutable(____)~42cfff.md) — Returns a Boolean value that indicates whether a given bundle is loaded or appears to be loadable.
- [`CFBundleLoadExecutableAndReturnError(_:_:)`](cfbundleloadexecutableandreturnerror(____)~c4a5ac.md) — Returns a Boolean value that indicates whether a given bundle is loaded, attempting to load it if necessary.
- [`CFBundleUnloadExecutable(_:)`](cfbundleunloadexecutable(__)~862c00.md) — Unloads the main executable for the specified bundle.
