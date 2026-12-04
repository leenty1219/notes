---
title: "webFrame"
path: /documentation/objectivec/nsobject-swift.class/webframe
url: https://developer.apple.com/documentation/objectivec/nsobject-swift.class/webframe
kind: property
module: Objective-C Runtime
platforms: "macOS"
---

# webFrame

*Instance Property*

Returns the `WebFrame` that contains the plug-in.

**Availability:** macOS

```swift
var webFrame: WebFrame! { get }
```

## Return Value

The WebFrame that contains the plug-in.

## Discussion

Only implemented by containers that are based on the WebKit’s plug-in architecture.

## See Also

### Obtaining information about the container

- [`webPlugInContainerSelectionColor`](webplugincontainerselectioncolor.md) — Returns the plug-in selection color.
