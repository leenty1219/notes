---
title: "previewContext(_:isStale:viewKind:)"
path: /documentation/activitykit/activityattributes/previewcontext(_:isstale:viewkind:)
url: https://developer.apple.com/documentation/activitykit/activityattributes/previewcontext(_:isstale:viewkind:)
kind: method
module: ActivityKit
platforms: "iOS 16.2+, iPadOS 16.2+"
---

# previewContext(_:isStale:viewKind:)

*Instance Method*

Generates a preview for a Live Activity.

**Availability:** iOS 16.2+, iPadOS 16.2+

```swift
func previewContext(_ contentState: Self.ContentState, isStale: Bool = false, viewKind: ActivityPreviewViewKind) -> some View

```

## Parameters

- `contentState`: The dynamic content of the Live Activity.
- `isStale`: A Boolean that indicates whether the content of a Live Activity is out of date.
- `viewKind`: A value that determines which Live Activity presentation to render for this preview.
