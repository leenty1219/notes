---
title: "ShowsSnippetView"
path: /documentation/appintents/showssnippetview
url: https://developer.apple.com/documentation/appintents/showssnippetview
kind: protocol
module: App Intents
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+"
---

# ShowsSnippetView

*Protocol*

The result of performing an action that delivers a view back to the initiator of the action.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+

```swift
protocol ShowsSnippetView : IntentResult where Self.Snippet == _SnippetViewContainer
```

## Mentioned in

- [Displaying static and interactive snippets](displaying-static-and-interactive-snippets.md)
- [Creating your first app intent](creating-your-first-app-intent.md)

## Overview

When someone performs an action with Siri AI that invokes your app intent, the system might not display the `ShowsSnippetView` you return as an intent result.

## Relationships

### Inherits From

- [`IntentResult`](intentresult.md) — A type that contains the result of performing an action, and includes optional information to deliver back to the initiator.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

### Conforming Types

- [`IntentResultContainer`](intentresultcontainer.md) — An object that represents the output of a completed intent.

## See Also

### Results

- [`IntentResult`](intentresult.md) — A type that contains the result of performing an action, and includes optional information to deliver back to the initiator.
- [`IntentDialog`](intentdialog.md) — The text you want the system to display, or speak, when requesting a value, asking for disambiguation, or confirming an action.
- [`IntentResultContainer`](intentresultcontainer.md) — An object that represents the output of a completed intent.
- [`ProvidesDialog`](providesdialog.md) — The result of performing an action that delivers a dialog back to the initiator of the action.
- [`ReturnsValue`](returnsvalue.md) — The result of performing an action that delivers a value back to the initiator.
- [`ResultsCollection`](resultscollection.md) — A protocol representing a collection of returned items with support for sectioning.
- [`OpensIntent`](opensintent.md) — A result type that indicates your app intent returns another app intent.
