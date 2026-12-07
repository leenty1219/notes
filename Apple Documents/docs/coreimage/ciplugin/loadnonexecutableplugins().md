---
title: "loadNonExecutablePlugIns()"
path: /documentation/coreimage/ciplugin/loadnonexecutableplugins()
url: https://developer.apple.com/documentation/coreimage/ciplugin/loadnonexecutableplugins()
kind: method
module: Core Image
platforms: "macOS 10.4+"
---

# loadNonExecutablePlugIns()

*Type Method*

Scans directories for plugins.

**Availability:** macOS 10.4+

```swift
class func loadNonExecutablePlugIns()
```

## Discussion

This call scans for plugins with the extension `.plugin` in the following directories:

- /Library/Graphics/Image Units
- ~Library/Graphics/Image Units

This call adds new plug-ins. It doesn’t remove any plug-ins.

## See Also

### Loading Plug-ins

- [`loadNonExecutablePlugIn(_:)`](loadnonexecutableplugin(__)~e6c63c.md) — Loads a non-executable plug-in specified by its URL.
