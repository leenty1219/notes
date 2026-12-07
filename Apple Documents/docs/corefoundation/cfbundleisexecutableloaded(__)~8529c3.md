---
title: "CFBundleIsExecutableLoaded(_:)"
path: /documentation/corefoundation/cfbundleisexecutableloaded(_:)
url: https://developer.apple.com/documentation/corefoundation/cfbundleisexecutableloaded(_:)
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFBundleIsExecutableLoaded(_:)

*Function*

Obtains information about the load status for a bundle’s main executable.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFBundleIsExecutableLoaded(_ bundle: CFBundle!) -> Bool
```

## Parameters

- `bundle`: The bundle to examine.

## Return Value

`true` if `bundle`’s main executable has been loaded, otherwise `false`.

## See Also

### Loading and Unloading a Bundle

- [`CFBundlePreflightExecutable(_:_:)`](cfbundlepreflightexecutable(____)~42cfff.md) — Returns a Boolean value that indicates whether a given bundle is loaded or appears to be loadable.
- [`CFBundleLoadExecutable(_:)`](cfbundleloadexecutable(__)~c3eee0.md) — Loads a bundle’s main executable code into memory and dynamically links it into the running application.
- [`CFBundleLoadExecutableAndReturnError(_:_:)`](cfbundleloadexecutableandreturnerror(____)~c4a5ac.md) — Returns a Boolean value that indicates whether a given bundle is loaded, attempting to load it if necessary.
- [`CFBundleUnloadExecutable(_:)`](cfbundleunloadexecutable(__)~862c00.md) — Unloads the main executable for the specified bundle.
