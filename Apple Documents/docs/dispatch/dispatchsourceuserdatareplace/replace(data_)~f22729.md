---
title: "replace(data:)"
path: /documentation/dispatch/dispatchsourceuserdatareplace/replace(data:)
url: https://developer.apple.com/documentation/dispatch/dispatchsourceuserdatareplace/replace(data:)
kind: method
module: Dispatch
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# replace(data:)

*Instance Method*

Replaces the current pending data with the new value you provide.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func replace(data: UInt)
```

## Parameters

- `data`: The data that replaces the current pending value.

## Discussion

After you call this method, the dispatch source submits its event handler to its target queue to process the data. If you specify `0` for the data parameter, the dispatch source does not submit its event hander for execution.
