---
title: "filePresenters"
path: /documentation/foundation/nsfilecoordinator/filepresenters
url: https://developer.apple.com/documentation/foundation/nsfilecoordinator/filepresenters
kind: property
module: Foundation
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# filePresenters

*Type Property*

Returns an array containing the currently registered file presenter objects.

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
class var filePresenters: [any NSFilePresenter] { get }
```

## Return Value

An array of objects that conform to the [`NSFilePresenter`](../nsfilepresenter.md) protocol.

## See Also

### Managing File Presenters

- [`addFilePresenter(_:)`](addfilepresenter(__)~d9995a.md) — Registers the specified file presenter object so that it can receive notifications.
- [`removeFilePresenter(_:)`](removefilepresenter(__)~206a6d.md) — Unregisters the specified file presenter object.
- [`purposeIdentifier`](purposeidentifier.md) — A string that uniquely identifies the file access that was performed by this file coordinator.
