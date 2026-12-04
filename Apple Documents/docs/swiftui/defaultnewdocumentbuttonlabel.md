---
title: "DefaultNewDocumentButtonLabel"
path: /documentation/swiftui/defaultnewdocumentbuttonlabel
url: https://developer.apple.com/documentation/swiftui/defaultnewdocumentbuttonlabel
kind: struct
module: SwiftUI
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, visionOS 27.0+"
---

# DefaultNewDocumentButtonLabel

*Structure*

The default label used for a new document button.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, visionOS 27.0+

```swift
@MainActor @preconcurrency struct DefaultNewDocumentButtonLabel
```

## Overview

You don’t use this type directly. Instead, [`NewDocumentButton`](newdocumentbutton.md) uses it automatically depending on how you create a button.

## Relationships

### Conforms To

- [`View`](view.md) — A type that represents part of your app’s user interface and provides modifiers that you use to configure views.

## See Also

### Configuring the document launch experience

- [`DocumentGroupLaunchScene`](documentgrouplaunchscene.md) — A launch scene for document-based applications.
- [`documentLaunchTitle(_:)`](scene/documentlaunchtitle(__)~3ccbd9.md) — Sets the title displayed on the document launch card.
- [`documentLaunchSubtitle(_:)`](scene/documentlaunchsubtitle(__)~125cdb.md) — Sets the subtitle displayed beneath the title on the document launch card.
- [`DocumentLaunchView`](documentlaunchview.md) — A view to present when launching document-related user experience.
- [`documentLaunchTitle(_:)`](view/documentlaunchtitle(__)~3ccbd9.md) — Sets the title displayed on the document launch card.
- [`documentLaunchSubtitle(_:)`](view/documentlaunchsubtitle(__)~125cdb.md) — Sets the subtitle displayed beneath the title on the document launch card.
- [`documentBrowserContextMenu(_:)`](view/documentbrowsercontextmenu(__)~8eaa6e.md) — Adds to a `DocumentLaunchView` actions that accept a list of selected files as their parameter.
- [`DocumentLaunchGeometryProxy`](documentlaunchgeometryproxy.md) — A proxy for access to the frame of the scene and its title view.
- [`DefaultDocumentGroupLaunchActions`](defaultdocumentgrouplaunchactions.md) — The default actions for the document group launch scene and the document launch view.
- [`NewDocumentButton`](newdocumentbutton.md) — A button that creates and opens new documents.
- [`DocumentCreationSource`](documentcreationsource.md) — Describes the source used to create a new document.
