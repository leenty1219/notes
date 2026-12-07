---
title: "displaySyncEnabled"
path: /documentation/quartzcore/cametallayer/displaysyncenabled
url: https://developer.apple.com/documentation/quartzcore/cametallayer/displaysyncenabled
kind: property
module: Core Animation
platforms: "Mac Catalyst 13.1+, macOS 10.13+"
---

# displaySyncEnabled

*Instance Property*

A Boolean value that determines whether the layer synchronizes its updates to the display’s refresh rate.

**Availability:** Mac Catalyst 13.1+, macOS 10.13+

```swift
var displaySyncEnabled: Bool { get set }
```

## Discussion

Set this value to [`true`](../../swift/true.md) to synchronize the presentation of the layer’s contents with the display’s refresh, also known as *vsync* or *vertical sync*. If [`false`](../../swift/false.md), the layer presents new content more quickly, but possibly with brief visual artifacts (*screen tearing*).

The default value is [`true`](../../swift/true.md).

## See Also

### Configuring Presentation Behavior

- [`presentsWithTransaction`](presentswithtransaction.md) — A Boolean value that determines whether the layer presents its content using a Core Animation transaction.
