---
title: "webPlugInContainerLoad(_:inFrame:)"
path: /documentation/objectivec/nsobject-swift.class/webplugincontainerload(_:inframe:)
url: https://developer.apple.com/documentation/objectivec/nsobject-swift.class/webplugincontainerload(_:inframe:)
kind: method
module: Objective-C Runtime
platforms: "macOS"
---

# webPlugInContainerLoad(_:inFrame:)

*Instance Method*

Loads a URL into a web frame.

**Availability:** macOS

```swift
func webPlugInContainerLoad(_ request: URLRequest!, inFrame target: String!)
```

## Parameters

- `request`: The request that specifies the URL.
- `target`: The frame into which the URL is loaded.

## Discussion

If the frame specified by `target` is not found, a new window is opened, loaded with the URL request, and given the specified frame name. If `target` is `nil`, the frame enclosing the plug-in is loaded with the URL request.

## See Also

### Performing actions on the enclosing container

- [`webPlugInContainerShowStatus(_:)`](webplugincontainershowstatus(__)~e2f5d2.md) — Tells the container to show a status message.
