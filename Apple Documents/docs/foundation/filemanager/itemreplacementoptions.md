---
title: "FileManager.ItemReplacementOptions"
path: /documentation/foundation/filemanager/itemreplacementoptions
url: https://developer.apple.com/documentation/foundation/filemanager/itemreplacementoptions
kind: struct
module: Foundation
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# FileManager.ItemReplacementOptions

*Structure*

Options for specifying the behavior of file replacement operations.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
struct ItemReplacementOptions
```

## Overview

These options are used by [`replaceItem(at:withItemAt:backupItemName:options:resultingItemURL:)`](replaceitem(at_withitemat_backupitemname_options_resultingitemurl_)~9c845a.md).

## Topics

### Using File Replacement Options

- [`init(rawValue:)`](itemreplacementoptions/init(rawvalue_)~856649.md) — Creates a value for a file replacement operation.
- [`usingNewMetadataOnly`](itemreplacementoptions/usingnewmetadataonly.md) — Only metadata from the new item is used, and metadata from the original item isn’t preserved (default).
- [`withoutDeletingBackupItem`](itemreplacementoptions/withoutdeletingbackupitem.md) — The backup item remains in place after a successful replacement.

## Relationships

### Conforms To

- [`BitwiseCopyable`](../../swift/bitwisecopyable.md)
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`ExpressibleByArrayLiteral`](../../swift/expressiblebyarrayliteral.md) — A type that can be initialized using an array literal.
- [`OptionSet`](../../swift/optionset.md) — A type that presents a mathematical set interface to a bit set.
- [`RawRepresentable`](../../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
- [`SetAlgebra`](../../swift/setalgebra.md) — A type that provides mathematical set operations.

## See Also

### Replacing items

- [`replaceItemAt(_:withItemAt:backupItemName:options:)`](replaceitemat(__withitemat_backupitemname_options_)~686b1b.md) — Replaces the contents of the item at the specified URL in a manner that ensures no data loss occurs.
- [`replaceItem(at:withItemAt:backupItemName:options:resultingItemURL:)`](replaceitem(at_withitemat_backupitemname_options_resultingitemurl_)~9c845a.md) — Replaces the contents of the item at the specified URL in a manner that ensures no data loss occurs.
