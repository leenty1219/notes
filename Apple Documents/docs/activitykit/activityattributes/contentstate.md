---
title: "ContentState"
path: /documentation/activitykit/activityattributes/contentstate
url: https://developer.apple.com/documentation/activitykit/activityattributes/contentstate
kind: associatedtype
module: ActivityKit
platforms: "iOS 16.1+, iPadOS 16.1+"
---

# ContentState

*Associated Type*

The associated type that describes the dynamic content of a Live Activity.

**Availability:** iOS 16.1+, iPadOS 16.1+

```swift
associatedtype ContentState : Decodable, Encodable, Hashable
```

## Discussion

The dynamic data of a Live Activity that’s encoded by `ContentState` can’t exceed 4KB.
