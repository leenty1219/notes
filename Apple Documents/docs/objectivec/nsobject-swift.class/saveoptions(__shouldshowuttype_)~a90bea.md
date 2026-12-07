---
title: "saveOptions(_:shouldShowUTType:)"
path: /documentation/objectivec/nsobject-swift.class/saveoptions(_:shouldshowuttype:)
url: https://developer.apple.com/documentation/objectivec/nsobject-swift.class/saveoptions(_:shouldshowuttype:)
kind: method
module: Objective-C Runtime
platforms: "macOS 10.6+"
---

# saveOptions(_:shouldShowUTType:)

*Instance Method*

Called to determine if the specified uniform type identifier should be shown in the save panel.

**Availability:** macOS 10.6+

```swift
func saveOptions(_ saveOptions: IKSaveOptions!, shouldShowUTType utType: String!) -> Bool
```

## Parameters

- `saveOptions`: The `IKSaveOptions` instance that called the delegate.
- `utType`: The uniform type identifier to test.

## Return Value

[`YES`](../yes.md) if the specified type should be shown in the save options, otherwise [`NO`](../no.md).
