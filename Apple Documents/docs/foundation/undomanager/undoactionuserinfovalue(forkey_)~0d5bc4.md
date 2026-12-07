---
title: "undoActionUserInfoValue(forKey:)"
path: /documentation/foundation/undomanager/undoactionuserinfovalue(forkey:)
url: https://developer.apple.com/documentation/foundation/undomanager/undoactionuserinfovalue(forkey:)
kind: method
module: Foundation
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+"
---

# undoActionUserInfoValue(forKey:)

*Instance Method*

Retrieves the undo action’s user info value for the given key.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+

```swift
func undoActionUserInfoValue(forKey key: UndoManager.UserInfoKey) -> Any?
```

## Parameters

- `key`: The key associated with the value to return.

## Return Value

The value that you previously registered to this key with [`setActionUserInfoValue(_:forKey:)`](setactionuserinfovalue(__forkey_)~ceb6ba.md), or `nil` if the key is absent.

## Discussion

Use this method to retrieve a user info value for the undo action you previously set with [`setActionUserInfoValue(_:forKey:)`](setactionuserinfovalue(__forkey_)~ceb6ba.md).

In this example, an app’s `undoButton()` method provides a SwiftUI view that incorporates a previously assigned icon for the undo action:

```swift
func undoButton() -> some SwiftUI.View {
    Button(action: {
        self.undoManager.undo()
    }) {
        Label(self.undoManager.undoActionName,
              image: self.undoManager.undoActionUserInfoValue(forKey: .icon) as? Image)
    }
}
```

## See Also

### Working with user info

- [`setActionUserInfoValue(_:forKey:)`](setactionuserinfovalue(__forkey_)~ceb6ba.md) — Sets a user info value for an undo or redo action.
- [`redoActionUserInfoValue(forKey:)`](redoactionuserinfovalue(forkey_)~e57b9a.md) — Retrieves the redo action’s user info value for the given key.
- [`UndoManager.UserInfoKey`](userinfokey.md) — An extensible namespace for undo and redo user info keys.
