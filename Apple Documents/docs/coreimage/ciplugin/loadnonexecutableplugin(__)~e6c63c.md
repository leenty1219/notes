---
title: "loadNonExecutablePlugIn(_:)"
path: /documentation/coreimage/ciplugin/loadnonexecutableplugin(_:)
url: https://developer.apple.com/documentation/coreimage/ciplugin/loadnonexecutableplugin(_:)
kind: method
module: Core Image
platforms: "macOS 10.15+"
---

# loadNonExecutablePlugIn(_:)

*Type Method*

Loads a non-executable plug-in specified by its URL.

**Availability:** macOS 10.15+

```swift
class func loadNonExecutablePlugIn(_ url: URL!)
```

## Parameters

- `url`: The location of the plugin to load.

## Discussion

If the filters contain executable code the plugin isn’t loaded.

## See Also

### Loading Plug-ins

- [`loadNonExecutablePlugIns()`](loadnonexecutableplugins().md) — Scans directories for plugins.
