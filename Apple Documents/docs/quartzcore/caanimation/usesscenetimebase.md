---
title: "usesSceneTimeBase"
path: /documentation/quartzcore/caanimation/usesscenetimebase
url: https://developer.apple.com/documentation/quartzcore/caanimation/usesscenetimebase
kind: property
module: Core Animation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS"
---

# usesSceneTimeBase

*Instance Property*

For animations attached to SceneKit objects, a Boolean value that determines whether the animation is evaluated using the scene time or the system time.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS

```swift
var usesSceneTimeBase: Bool { get set }
```

## Discussion

If the value of this property is [`true`](../../swift/true.md), animation timing is governed by the currentTime property of the view, layer, or custom renderer responsible for drawing the scene. The default value is [`false`](../../swift/false.md).

To attach animations to SceneKit objects, see [`SCNAnimatable`](../../scenekit/scnanimatable.md).
