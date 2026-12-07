---
title: "add(data:)"
path: /documentation/dispatch/dispatchsourceuserdataadd/add(data:)
url: https://developer.apple.com/documentation/dispatch/dispatchsourceuserdataadd/add(data:)
kind: method
module: Dispatch
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# add(data:)

*Instance Method*

Adds the value to the current pending data.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func add(data: UInt)
```

## Parameters

- `data`: The value you want to add the dispatch source.

## Discussion

After you call this method, the dispatch source submits its event handler to its target queue to process the data. If you specify `0` for the data parameter, the dispatch source does not submit its event hander for execution.
