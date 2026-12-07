---
title: "removeFilePresenter(_:)"
path: /documentation/foundation/nsfilecoordinator/removefilepresenter(_:)
url: https://developer.apple.com/documentation/foundation/nsfilecoordinator/removefilepresenter(_:)
kind: method
module: Foundation
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# removeFilePresenter(_:)

*Type Method*

Unregisters the specified file presenter object.

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
class func removeFilePresenter(_ filePresenter: any NSFilePresenter)
```

## Parameters

- `filePresenter`: The file presenter object to unregister. If the object is not currently registered, this method does nothing.

## Discussion

Call this method to unregister file presenters before those objects are deallocated, even in a garbage-collected application.

## See Also

### Managing File Presenters

- [`addFilePresenter(_:)`](addfilepresenter(__)~d9995a.md) — Registers the specified file presenter object so that it can receive notifications.
- [`filePresenters`](filepresenters.md) — Returns an array containing the currently registered file presenter objects.
- [`purposeIdentifier`](purposeidentifier.md) — A string that uniquely identifies the file access that was performed by this file coordinator.
