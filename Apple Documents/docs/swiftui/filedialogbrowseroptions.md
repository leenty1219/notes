---
title: "FileDialogBrowserOptions"
path: /documentation/swiftui/filedialogbrowseroptions
url: https://developer.apple.com/documentation/swiftui/filedialogbrowseroptions
kind: struct
module: SwiftUI
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, visionOS 1.0+"
---

# FileDialogBrowserOptions

*Structure*

The way that file dialogs present the file system.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, visionOS 1.0+

```swift
struct FileDialogBrowserOptions
```

## Overview

Apply the options using the [`fileDialogBrowserOptions(_:)`](view/filedialogbrowseroptions(__)~fff738.md) modifier.

## Topics

### Getting browser options

- [`displayFileExtensions`](filedialogbrowseroptions/displayfileextensions.md) — On iOS, configures the `fileExporter`, `fileImporter`, or `fileMover` to show or hide file extensions. Default behavior is to hide them. On macOS, this option has no effect.
- [`enumeratePackages`](filedialogbrowseroptions/enumeratepackages.md) — Allows enumerating packages contents in contrast to the default behavior when packages are represented flatly, similar to files.
- [`includeHiddenFiles`](filedialogbrowseroptions/includehiddenfiles.md) — Displays the files that are hidden by default.

## Relationships

### Conforms To

- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`ExpressibleByArrayLiteral`](../swift/expressiblebyarrayliteral.md) — A type that can be initialized using an array literal.
- [`OptionSet`](../swift/optionset.md) — A type that presents a mathematical set interface to a bit set.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`SetAlgebra`](../swift/setalgebra.md) — A type that provides mathematical set operations.

## See Also

### Configuring a file dialog

- [`fileDialogBrowserOptions(_:)`](view/filedialogbrowseroptions(__)~fff738.md) — On macOS, configures the `fileExporter`, `fileImporter`, or `fileMover` to provide a refined URL search experience: include or exclude hidden files, allow searching by tag, etc.
- [`fileDialogConfirmationLabel(_:)`](view/filedialogconfirmationlabel(__)~aceeba.md) — On macOS, configures the `fileExporter`, `fileImporter`, or `fileMover` with a custom confirmation button label.
- [`fileDialogCustomizationID(_:)`](view/filedialogcustomizationid(__)~5f4269.md) — On macOS, configures the `fileExporter`, `fileImporter`, or `fileMover` to persist and restore the file dialog configuration.
- [`fileDialogDefaultDirectory(_:)`](view/filedialogdefaultdirectory(__)~329dd9.md) — Configures the `fileExporter`, `fileImporter`, or `fileMover` to open with the specified default directory.
- [`fileDialogImportsUnresolvedAliases(_:)`](view/filedialogimportsunresolvedaliases(__)~c56fc8.md) — On macOS, configures the `fileExporter`, `fileImporter`, or `fileMover` behavior when a user chooses an alias.
- [`fileDialogMessage(_:)`](view/filedialogmessage(__)~6d65a9.md) — On macOS, configures the `fileExporter`, `fileImporter`, or `fileMover` with a custom message that is presented to the user, similar to a title.
- [`fileDialogURLEnabled(_:)`](view/filedialogurlenabled(__)~f65118.md) — On macOS, configures the `fileImporter` or `fileMover` to conditionally disable presented URLs.
