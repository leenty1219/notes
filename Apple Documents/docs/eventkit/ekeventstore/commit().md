---
title: "commit()"
path: /documentation/eventkit/ekeventstore/commit()
url: https://developer.apple.com/documentation/eventkit/ekeventstore/commit()
kind: method
module: EventKit
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.8+, visionOS 1.0+"
---

# commit()

*Instance Method*

Commits all unsaved changes to the event store.

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.8+, visionOS 1.0+

```swift
func commit() throws
```

## Mentioned in

- [Creating events and reminders](../creating-events-and-reminders.md)

## Discussion

This method allows you to save batched changes to the event store. For example, if you pass [`false`](../../swift/false.md) as the `commit` parameter to the [`saveCalendar(_:commit:)`](savecalendar(__commit_)~7ba42d.md), [`removeCalendar(_:commit:)`](removecalendar(__commit_)~3e070d.md), [`save(_:span:commit:)`](save(__span_commit_)~e5b697.md), or [`remove(_:span:commit:)`](remove(__span_commit_)~5f15e4.md) methods, the changes aren’t saved until [`commit()`](commit().md) is invoked. Likewise, if you pass [`true`](../../swift/true.md) as the `commit` parameter to the above methods, you don’t need to call [`commit()`](commit().md).

> **Handling Errors in Swift**
>
>  In Swift, this method returns `Void` and is marked with the `throws` keyword to indicate that it throws an error in cases of failure. Call this method in a `try` expression and handle any errors in the `catch` clauses of a `do` statement, as described in [Error Handling](https://docs.swift.org/swift-book/LanguageGuide/ErrorHandling.html) in [The Swift Programming Language](https://docs.swift.org/swift-book/) and `About Imported Cocoa Error Parameters`.

## See Also

### Saving and restoring state

- [`reset()`](reset().md) — Reverts the event store to its saved state.
- [`refreshSourcesIfNecessary()`](refreshsourcesifnecessary().md) — Pulls new data from remote sources, if necessary.
