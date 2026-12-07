---
title: "handle(_:client:)"
path: /documentation/objectivec/nsobject-swift.class/handle(_:client:)
url: https://developer.apple.com/documentation/objectivec/nsobject-swift.class/handle(_:client:)
kind: method
module: Objective-C Runtime
platforms: "macOS"
---

# handle(_:client:)

*Instance Method*

Handles key down and mouse events.

**Availability:** macOS

```swift
func handle(_ event: NSEvent!, client sender: Any!) -> Bool
```

## Parameters

- `event`: The event to handle.
- `sender`: The client object sending the event.

## Return Value

[`YES`](../yes.md) if the event is handled; otherwise [`NO`](../no.md).
