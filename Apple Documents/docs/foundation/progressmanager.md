---
title: "ProgressManager"
path: /documentation/foundation/progressmanager
url: https://developer.apple.com/documentation/foundation/progressmanager
kind: class
module: Foundation
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+"
---

# ProgressManager

*Class*

An object that conveys ongoing progress to the user for a specified task.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+

```swift
@dynamicMemberLookup final class ProgressManager
```

## Topics

### Protocols

- [`ProgressManager.Property`](progressmanager/property.md) — A type that conveys additional task-specific information on progress.

### Initializers

- [`init(totalCount:)`](progressmanager/init(totalcount_)~1c1e75.md) — Initializes `self` with `totalCount`.

### Instance Properties

- [`completedCount`](progressmanager/completedcount.md) — The completed units of work.
- [`fractionCompleted`](progressmanager/fractioncompleted.md) — The proportion of work completed. This takes into account the fraction completed in its children instances if children are present. If `self` is indeterminate, the value will be 0.0.
- [`isFinished`](progressmanager/isfinished.md) — The state of completion of work. If `completedCount` >= `totalCount`, the value will be `true`.
- [`isIndeterminate`](progressmanager/isindeterminate.md) — The state of initialization of `totalCount`. If `totalCount` is `nil`, the value will be `true`.
- [`reporter`](progressmanager/reporter.md) — A `ProgressReporter` instance, used for providing read-only observation of progress updates or composing into other `ProgressManager`s.
- [`totalCount`](progressmanager/totalcount.md) — The total units of work.

### Instance Methods

- [`assign(count:to:)`](progressmanager/assign(count_to_)-87zdf~e92468.md) — Adds a Foundation’s `Progress` instance as a child which constitutes a certain `count` of `self`’s `totalCount`.
- [`assign(count:to:)`](progressmanager/assign(count_to_)-98a77~b27159.md) — Adds a `ProgressReporter` as a child, with its progress representing a portion of `self`’s progress.
- [`complete(count:)`](progressmanager/complete(count_)~2d1a44.md) — Increases `completedCount` by `count`.
- [`setCounts(_:)`](progressmanager/setcounts(__)~19f582.md)
- [`subprogress(assigningCount:)`](progressmanager/subprogress(assigningcount_)~18c71f.md) — Returns a `Subprogress` representing a portion of `self` which can be passed to any method that reports progress.
- [`summary(of:)`](progressmanager/summary(of_)-3kyy8~1e7048.md) — Returns a summary for a custom URL property across the progress subtree.
- [`summary(of:)`](progressmanager/summary(of_)-3r60q~bc35cc.md) — Returns a summary for a custom integer property across the progress subtree.
- [`summary(of:)`](progressmanager/summary(of_)-3voby~05485d.md) — Returns a summary for a custom double property across the progress subtree.
- [`summary(of:)`](progressmanager/summary(of_)-73lzs~be1d2a.md) — Returns a summary for a custom duration property across the progress subtree.
- [`summary(of:)`](progressmanager/summary(of_)-7jb53~fef508.md) — Returns a summary for a custom unsigned integer property across the progress subtree.
- [`summary(of:)`](progressmanager/summary(of_)-bfr7~1dcaf9.md) — Returns a summary for a custom string property across the progress subtree.
- [`summary(of:)`](progressmanager/summary(of_)-txm5~088272.md) — Returns a summary for a custom unsigned integer property across the progress subtree.

### Subscripts

- [`subscript(dynamicMember:)`](progressmanager/subscript(dynamicmember_)-1qb7p~499219.md) — Gets or sets custom integer properties.
- [`subscript(dynamicMember:)`](progressmanager/subscript(dynamicmember_)-5rh0j~1497a0.md) — Gets or sets custom string properties.
- [`subscript(dynamicMember:)`](progressmanager/subscript(dynamicmember_)-5rw99~6563ab.md) — Gets or sets custom duration properties.
- [`subscript(dynamicMember:)`](progressmanager/subscript(dynamicmember_)-62at9~5f0898.md) — Gets or sets custom double properties.
- [`subscript(dynamicMember:)`](progressmanager/subscript(dynamicmember_)-7h16n~d4d3ed.md) — Gets or sets custom unsigned integer properties.
- [`subscript(dynamicMember:)`](progressmanager/subscript(dynamicmember_)-7r4v2~6c4fa9.md) — Gets or sets custom URL properties.
- [`subscript(dynamicMember:)`](progressmanager/subscript(dynamicmember_)-8tb3b~734922.md) — Gets or sets custom unsigned integer properties.

### Enumerations

- [`ProgressManager.Properties`](progressmanager/properties.md)

### Default Implementations

- [CustomDebugStringConvertible Implementations](progressmanager/customdebugstringconvertible-implementations.md)
- [CustomStringConvertible Implementations](progressmanager/customstringconvertible-implementations.md)
- [Equatable Implementations](progressmanager/equatable-implementations.md)

## Relationships

### Conforms To

- [`Copyable`](../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Escapable`](../swift/escapable.md) — A type whose values can persist beyond their immediate local scope.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`Observable`](../observation/observable.md) — A type that emits notifications to observers when underlying data changes.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
