---
title: "inputText(_:client:)"
path: /documentation/objectivec/nsobject-swift.class/inputtext(_:client:)
url: https://developer.apple.com/documentation/objectivec/nsobject-swift.class/inputtext(_:client:)
kind: method
module: Objective-C Runtime
platforms: "macOS"
---

# inputText(_:client:)

*Instance Method*

Handles key down events that do not map to an action method.

**Availability:** macOS

```swift
func inputText(_ string: String!, client sender: Any!) -> Bool
```

## Parameters

- `string`: The key down event, which is the text input by the client.
- `sender`: The client object sending the key down events.

## Return Value

[`YES`](../yes.md) if the input is accepted; otherwise [`NO`](../no.md).

## Discussion

An input method should implement this method when using key binding (that is, it implements [`didCommand(by:client:)`](didcommand(by_client_)~dc4472.md)).
