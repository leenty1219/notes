---
title: "ProgressReporter"
path: /documentation/foundation/progressreporter
url: https://developer.apple.com/documentation/foundation/progressreporter
kind: class
module: Foundation
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+"
---

# ProgressReporter

*Class*

ProgressReporter is a wrapper for ProgressManager that carries information about ProgressManager.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+

```swift
@dynamicMemberLookup final class ProgressReporter
```

## Overview

It is read-only and can be added as a child of another ProgressManager.

## Topics

### Instance Properties

- [`completedCount`](progressreporter/completedcount.md) — The completed units of work. If `self` is indeterminate, the value will be 0.
- [`debugDescription`](progressreporter/debugdescription.md) — A textual representation of the progress reporter suitable for debugging.
- [`description`](progressreporter/description.md) — A textual representation of the progress reporter.
- [`fractionCompleted`](progressreporter/fractioncompleted.md) — The proportion of work completed. This takes into account the fraction completed in its children instances if children are present. If `self` is indeterminate, the value will be 0.
- [`isFinished`](progressreporter/isfinished.md) — The state of completion of work. If `completedCount` >= `totalCount`, the value will be `true`.
- [`isIndeterminate`](progressreporter/isindeterminate.md) — The state of initialization of `totalCount`. If `totalCount` is `nil`, the value will be `true`.
- [`totalCount`](progressreporter/totalcount.md) — The total units of work.

### Instance Methods

- [`summary(of:)`](progressreporter/summary(of_)-2qbq7~01ac9b.md) — Returns a summary for the specified unsigned integer array property across the progress subtree.
- [`summary(of:)`](progressreporter/summary(of_)-4lsh2~dc6e6a.md) — Returns a summary for the specified double property across the progress subtree.
- [`summary(of:)`](progressreporter/summary(of_)-5klzp~c23471.md) — Returns a summary for the specified string property across the progress subtree.
- [`summary(of:)`](progressreporter/summary(of_)-6x2a5~033987.md) — Returns a summary for the specified URL property across the progress subtree.
- [`summary(of:)`](progressreporter/summary(of_)-7u7bg~f59f54.md) — Returns a summary for the specified integer property across the progress subtree.
- [`summary(of:)`](progressreporter/summary(of_)-7xg8c~db3ff6.md) — Returns a summary for the specified unsigned integer property across the progress subtree.
- [`summary(of:)`](progressreporter/summary(of_)-vlsj~f783ca.md) — Returns a summary for the specified duration property across the progress subtree.

### Subscripts

- [`subscript(dynamicMember:)`](progressreporter/subscript(dynamicmember_)-114si~d9c362.md) — Gets or sets custom string properties.
- [`subscript(dynamicMember:)`](progressreporter/subscript(dynamicmember_)-1ubk6~687c17.md) — Gets or sets custom unsigned integer properties.
- [`subscript(dynamicMember:)`](progressreporter/subscript(dynamicmember_)-45eys~378654.md) — Gets or sets custom unsigned integer properties.
- [`subscript(dynamicMember:)`](progressreporter/subscript(dynamicmember_)-84opo~6bab4e.md) — Gets or sets custom URL properties.
- [`subscript(dynamicMember:)`](progressreporter/subscript(dynamicmember_)-9fd3u~451c17.md) — Gets or sets custom double properties.
- [`subscript(dynamicMember:)`](progressreporter/subscript(dynamicmember_)-9pcsi~a837c6.md) — Gets or sets custom integer properties.
- [`subscript(dynamicMember:)`](progressreporter/subscript(dynamicmember_)-cjlx~27e17a.md) — Gets or sets custom duration properties.

### Type Aliases

- [`ProgressReporter.Property`](progressreporter/property.md)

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
