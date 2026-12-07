---
title: "inputText(_:key:modifiers:client:)"
path: /documentation/objectivec/nsobject-swift.class/inputtext(_:key:modifiers:client:)
url: https://developer.apple.com/documentation/objectivec/nsobject-swift.class/inputtext(_:key:modifiers:client:)
kind: method
module: Objective-C Runtime
platforms: "macOS"
---

# inputText(_:key:modifiers:client:)

*Instance Method*

Receives Unicode, the key code that generated it, and any modifier flags.

**Availability:** macOS

```swift
func inputText(_ string: String!, key keyCode: Int, modifiers flags: Int, client sender: Any!) -> Bool
```

## Parameters

- `string`: The text input by the client.
- `keyCode`: The key code for the associated Unicode.
- `flags`: The modifier flags.
- `sender`: The client object.

## Return Value

[`YES`](../yes.md) if the input is  accepted; otherwise [`NO`](../no.md).
