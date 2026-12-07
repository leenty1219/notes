---
title: "webPlugInDestroy()"
path: /documentation/objectivec/nsobject-swift.class/webplugindestroy()
url: https://developer.apple.com/documentation/objectivec/nsobject-swift.class/webplugindestroy()
kind: method
module: Objective-C Runtime
platforms: "macOS"
---

# webPlugInDestroy()

*Instance Method*

Prepares the plug-in for deallocation.

**Availability:** macOS

```swift
func webPlugInDestroy()
```

## Discussion

Typically, this method frees the memory and other resources used by the plug-in. For example, if the plug-in had a copy of a WebPlugInContainer object, this method should relinquish ownership of that object. Do not send any other messages to the plug-in after invoking this method, because calling this method destroys the plug-in. No other methods in this interface may be called after the application has called this method.

## See Also

### Controlling the Plug-in

- [`webPlugInInitialize()`](webplugininitialize().md) — Initializes the plug-in.
- [`webPlugInStart()`](webpluginstart().md) — Tells the plug-in to start normal operation.
- [`webPlugInStop()`](webpluginstop().md) — Tells the plug-in to stop normal operation.
