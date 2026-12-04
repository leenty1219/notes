---
title: "priority"
path: /documentation/corespotlight/cssearchableitem/updatelisteneroptions-swift.struct/priority
url: https://developer.apple.com/documentation/corespotlight/cssearchableitem/updatelisteneroptions-swift.struct/priority
kind: property
module: Core Spotlight
platforms: "iOS 18.4+, iPadOS 18.4+, Mac Catalyst 18.4+, macOS 15.4+, visionOS 2.4+"
---

# priority

*Type Property*

An option to classify the priority of SMS message content. Specify this option only if your item contains messages.

**Availability:** iOS 18.4+, iPadOS 18.4+, Mac Catalyst 18.4+, macOS 15.4+, visionOS 2.4+

```swift
static var priority: CSSearchableItem.UpdateListenerOptions { get }
```

## See Also

### Getting the listener options attributes

- [`summarization`](summarization.md) — An option to summarize the contents of your searchable item. Specify this option only for items that contain emails, messages, or audio transcripts.
