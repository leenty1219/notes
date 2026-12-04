---
title: "ActivityAuthorizationInfo.ActivityEnablementUpdates.Iterator"
path: /documentation/activitykit/activityauthorizationinfo/activityenablementupdates-swift.struct/iterator
url: https://developer.apple.com/documentation/activitykit/activityauthorizationinfo/activityenablementupdates-swift.struct/iterator
kind: struct
module: ActivityKit
platforms: "iOS 16.1+, iPadOS 16.1+"
---

# ActivityAuthorizationInfo.ActivityEnablementUpdates.Iterator

*Structure*

An iterator for accessing individual data entries from the series.

**Availability:** iOS 16.1+, iPadOS 16.1+

```swift
struct Iterator
```

## Topics

### Instance Methods

- [`next()`](iterator/next().md) — Asynchronously advances to the next element and returns it, or ends the sequence if there is no next element.

## Relationships

### Conforms To

- [`AsyncIteratorProtocol`](../../../swift/asynciteratorprotocol.md) — A type that asynchronously supplies the values of a sequence one at a time.

## See Also

### Creating an iterator

- [`makeAsyncIterator()`](makeasynciterator().md) — Creates the asynchronous iterator that produces results from this asynchronous sequence.
- [`ActivityAuthorizationInfo.ActivityEnablementUpdates.Element`](element.md) — The type of element this asynchronous sequence produces.
