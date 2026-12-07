---
title: "IntentDialog"
path: /documentation/appintents/intentdialog
url: https://developer.apple.com/documentation/appintents/intentdialog
kind: struct
module: App Intents
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+"
---

# IntentDialog

*Structure*

The text you want the system to display, or speak, when requesting a value, asking for disambiguation, or confirming an action.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+

```swift
struct IntentDialog
```

## Mentioned in

- [Creating your first app intent](creating-your-first-app-intent.md)
- [Displaying static and interactive snippets](displaying-static-and-interactive-snippets.md)

## Overview

When someone performs an action with Siri AI that invokes your app intent, the system might not display the `IntentDialog` you return as an intent result.

## Topics

### Creating a dialog

- [`init(_:)`](intentdialog/init(__)~00a2b9.md) — The text you want the system to display, or speak, when requesting a value, asking for disambiguation, or confirming an action.
- [`init(full:supporting:)`](intentdialog/init(full_supporting_)~8719e5.md) — The text you want the system to display, or speak, when requesting a value, asking for disambiguation, or confirming an action.
- [`init(full:systemImageName:)`](intentdialog/init(full_systemimagename_)~8dc358.md) — The text you want the system to display, or speak, when requesting a value, asking for disambiguation, or confirming an action.
- [`init(full:supporting:systemImageName:)`](intentdialog/init(full_supporting_systemimagename_)~8ed28c.md) — The text you want the system to display, or speak, when requesting a value, asking for disambiguation, or confirming an action.

## Relationships

### Conforms To

- [`ExpressibleByExtendedGraphemeClusterLiteral`](../swift/expressiblebyextendedgraphemeclusterliteral.md) — A type that can be initialized with a string literal containing a single extended grapheme cluster.
- [`ExpressibleByStringInterpolation`](../swift/expressiblebystringinterpolation.md) — A type that can be initialized by string interpolation with a string literal that includes expressions.
- [`ExpressibleByStringLiteral`](../swift/expressiblebystringliteral.md) — A type that can be initialized with a string literal.
- [`ExpressibleByUnicodeScalarLiteral`](../swift/expressiblebyunicodescalarliteral.md) — A type that can be initialized with a string literal containing a single Unicode scalar value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Results

- [`IntentResult`](intentresult.md) — A type that contains the result of performing an action, and includes optional information to deliver back to the initiator.
- [`IntentResultContainer`](intentresultcontainer.md) — An object that represents the output of a completed intent.
- [`ProvidesDialog`](providesdialog.md) — The result of performing an action that delivers a dialog back to the initiator of the action.
- [`ReturnsValue`](returnsvalue.md) — The result of performing an action that delivers a value back to the initiator.
- [`ShowsSnippetView`](showssnippetview.md) — The result of performing an action that delivers a view back to the initiator of the action.
- [`ResultsCollection`](resultscollection.md) — A protocol representing a collection of returned items with support for sectioning.
- [`OpensIntent`](opensintent.md) — A result type that indicates your app intent returns another app intent.
