---
title: "IntentResult"
path: /documentation/appintents/intentresult
url: https://developer.apple.com/documentation/appintents/intentresult
kind: protocol
module: App Intents
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+"
---

# IntentResult

*Protocol*

A type that contains the result of performing an action, and includes optional information to deliver back to the initiator.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+

```swift
protocol IntentResult : Sendable
```

## Overview

Instead of implementing this protocol, use the [`ReturnsValue`](returnsvalue.md), [`OpensAppIntent`](intentresult/opensappintent.md), [`ProvidesDialog`](providesdialog.md), and [`ShowsSnippetView`](showssnippetview.md) type aliases on your [`perform()`](appintent/perform().md) implementation in combination with the [`result()`](intentresult/result().md) methods as shown in the following example:

```swift
func perform() async throws -> some ReturnsValue<Int> & OpensAppIntent {
    .result(value: 1, opensIntent: MyOpensIntent())
}
```

## Topics

### Getting the result value

- [`value`](intentresult/value-swift.property.md)

### Communicating the result to the user

- [`Dialog`](intentresult/dialog.md)

### Associated Types

- [`OpensAppIntent`](intentresult/opensappintent.md)
- [`Snippet`](intentresult/snippet.md)
- [`Value`](intentresult/value-swift.associatedtype.md)

### Type Methods

- [`result()`](intentresult/result().md) — Indicates the `AppIntent` finished performing
- [`result(actionButtonIntent:)`](intentresult/result(actionbuttonintent_)~7f1bfc.md) — Indicates the Intent finished performing with an `AppIntent` to continue with
- [`result(actionButtonIntent:activityIdentifier:)`](intentresult/result(actionbuttonintent_activityidentifier_)~19ee4f.md) — Indicates the Intent finished performing with an `AppIntent` to continue with
- [`result(actionButtonIntent:activityIdentifier:dialog:)`](intentresult/result(actionbuttonintent_activityidentifier_dialog_)~3e5a27.md) — Creates a result container with a follow-on intent, an identifier, and a dialog.
- [`result(actionButtonIntent:dialog:)`](intentresult/result(actionbuttonintent_dialog_)~e63768.md) — Indicates the Intent finished performing with an `AppIntent` to continue with
- [`result(content:)`](intentresult/result(content_)~469962.md) — Indicates the `AppIntent` finished performing
- [`result(dialog:)`](intentresult/result(dialog_)~183ac2.md) — Indicates the `AppIntent` finished performing
- [`result(dialog:content:)`](intentresult/result(dialog_content_)~62e837.md) — Indicates the `AppIntent` finished performing
- [`result(dialog:snippetIntent:)`](intentresult/result(dialog_snippetintent_)~16743b.md) — Indicates that a completed app intent displays an interactive snippet and a success dialog.
- [`result(dialog:view:)`](intentresult/result(dialog_view_)~201995.md) — Indicates the `AppIntent` finished performing
- [`result(opensIntent:)`](intentresult/result(opensintent_)-8t8q8~e57aac.md) — Indicates the `AppIntent` finished performing
- [`result(opensIntent:content:)`](intentresult/result(opensintent_content_)-2h5ux~b68fed.md)
- [`result(opensIntent:content:)`](intentresult/result(opensintent_content_)-965vk~34575a.md) — Indicates the `AppIntent` finished performing
- [`result(opensIntent:dialog:)`](intentresult/result(opensintent_dialog_)-64q5v~0c44f7.md) — Indicates the `AppIntent` finished performing
- [`result(opensIntent:dialog:content:)`](intentresult/result(opensintent_dialog_content_)-2g81m~f3d5c3.md)
- [`result(opensIntent:dialog:content:)`](intentresult/result(opensintent_dialog_content_)-9kg66~68deea.md) — Indicates the `AppIntent` finished performing
- [`result(opensIntent:dialog:snippetIntent:)`](intentresult/result(opensintent_dialog_snippetintent_)~d42004.md) — Indicates that a completed app intent displays an interactive snippet with a dialog and returns another intent to open the originating app.
- [`result(opensIntent:dialog:view:)`](intentresult/result(opensintent_dialog_view_)-1w6b6~4a298a.md) — Indicates the `AppIntent` finished performing
- [`result(opensIntent:dialog:view:)`](intentresult/result(opensintent_dialog_view_)-8wkpg~dc2fc7.md)
- [`result(opensIntent:snippetIntent:)`](intentresult/result(opensintent_snippetintent_)~17b702.md) — Indicates that a completed app intent displays an interactive snippet and returns another intent to open the originating app.
- [`result(opensIntent:view:)`](intentresult/result(opensintent_view_)-4l1d4~b4b14b.md)
- [`result(opensIntent:view:)`](intentresult/result(opensintent_view_)-5hm2s~43a007.md) — Indicates the `AppIntent` finished performing
- [`result(snippetIntent:)`](intentresult/result(snippetintent_)~477ec2.md) — Indicates that a completed app intent displays an interactive snippet.
- [`result(value:)`](intentresult/result(value_)~b736c5.md) — Indicates the `AppIntent` finished performing
- [`result(value:actionButtonIntent:)`](intentresult/result(value_actionbuttonintent_)~5844d0.md) — Indicates the Intent finished performing with an `AppIntent` to continue with
- [`result(value:actionButtonIntent:activityIdentifier:)`](intentresult/result(value_actionbuttonintent_activityidentifier_)~5a16e1.md) — Creates a result container with a value, a follow-on intent, and an identifier.
- [`result(value:actionButtonIntent:activityIdentifier:dialog:)`](intentresult/result(value_actionbuttonintent_activityidentifier_dialog_)~0154b0.md) — Indicates the Intent finished performing with an `AppIntent` to continue with
- [`result(value:actionButtonIntent:dialog:)`](intentresult/result(value_actionbuttonintent_dialog_)~ed7e78.md) — Indicates the Intent finished performing with an `AppIntent` to continue with
- [`result(value:content:)`](intentresult/result(value_content_)~24cb68.md) — Indicates the `AppIntent` finished performing
- [`result(value:dialog:)`](intentresult/result(value_dialog_)~4db0bd.md) — Indicates the `AppIntent` finished performing
- [`result(value:dialog:content:)`](intentresult/result(value_dialog_content_)~2b7150.md) — Indicates the `AppIntent` finished performing
- [`result(value:dialog:snippetIntent:)`](intentresult/result(value_dialog_snippetintent_)~bd3695.md) — Indicates that a completed app intent displays an interactive snippet with a dialog and returns a value.
- [`result(value:dialog:view:)`](intentresult/result(value_dialog_view_)~423674.md) — Indicates the `AppIntent` finished performing
- [`result(value:opensIntent:)`](intentresult/result(value_opensintent_)-8v5op~261fa4.md) — Indicates the `AppIntent` finished performing
- [`result(value:opensIntent:content:)`](intentresult/result(value_opensintent_content_)-2f6ht~3bce99.md) — Indicates the `AppIntent` finished performing
- [`result(value:opensIntent:content:)`](intentresult/result(value_opensintent_content_)-95tmb~9763c3.md)
- [`result(value:opensIntent:dialog:)`](intentresult/result(value_opensintent_dialog_)-1eg3x~217633.md) — Indicates the `AppIntent` finished performing
- [`result(value:opensIntent:dialog:content:)`](intentresult/result(value_opensintent_dialog_content_)-4iwem~b1360e.md)
- [`result(value:opensIntent:dialog:content:)`](intentresult/result(value_opensintent_dialog_content_)-mwwf~53bbad.md) — Indicates the `AppIntent` finished performing
- [`result(value:opensIntent:dialog:snippetIntent:)`](intentresult/result(value_opensintent_dialog_snippetintent_)~bf5f8f.md) — Indicates that a completed app intent displays an interactive snippet with a dialog and returns a value and another intent to open the originating app.
- [`result(value:opensIntent:dialog:view:)`](intentresult/result(value_opensintent_dialog_view_)-5sg4p~cfbbce.md)
- [`result(value:opensIntent:dialog:view:)`](intentresult/result(value_opensintent_dialog_view_)-88j6a~aea445.md) — Indicates the `AppIntent` finished performing
- [`result(value:opensIntent:snippetIntent:)`](intentresult/result(value_opensintent_snippetintent_)~c91621.md) — Indicates that a completed app intent displays an interactive snippet and returns a value and another intent to open the originating app.
- [`result(value:opensIntent:view:)`](intentresult/result(value_opensintent_view_)-12wbo~957786.md) — Indicates the `AppIntent` finished performing
- [`result(value:opensIntent:view:)`](intentresult/result(value_opensintent_view_)-5z5t0~04246d.md)
- [`result(value:snippetIntent:)`](intentresult/result(value_snippetintent_)~8eebdc.md) — Indicates that a completed app intent returns a value and displays an interactive snippet.
- [`result(value:view:)`](intentresult/result(value_view_)~730d06.md) — Indicates the `AppIntent` finished performing
- [`result(view:)`](intentresult/result(view_)~d19fdb.md) — Indicates the `AppIntent` finished performing

### Default Implementations

- [IntentResult Implementations](intentresult/intentresult-implementations.md)

## Relationships

### Inherits From

- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

### Inherited By

- [`OpensIntent`](opensintent.md) — A result type that indicates your app intent returns another app intent.
- [`ProvidesDialog`](providesdialog.md) — The result of performing an action that delivers a dialog back to the initiator of the action.
- [`ReturnsValue`](returnsvalue.md) — The result of performing an action that delivers a value back to the initiator.
- [`ShowsSnippetIntent`](showssnippetintent.md) — The result of performing an action that present a snippet generated by a `SnippetIntent`-conforming type.
- [`ShowsSnippetView`](showssnippetview.md) — The result of performing an action that delivers a view back to the initiator of the action.

### Conforming Types

- [`IntentResultContainer`](intentresultcontainer.md) — An object that represents the output of a completed intent.

## See Also

### Results

- [`IntentDialog`](intentdialog.md) — The text you want the system to display, or speak, when requesting a value, asking for disambiguation, or confirming an action.
- [`IntentResultContainer`](intentresultcontainer.md) — An object that represents the output of a completed intent.
- [`ProvidesDialog`](providesdialog.md) — The result of performing an action that delivers a dialog back to the initiator of the action.
- [`ReturnsValue`](returnsvalue.md) — The result of performing an action that delivers a value back to the initiator.
- [`ShowsSnippetView`](showssnippetview.md) — The result of performing an action that delivers a view back to the initiator of the action.
- [`ResultsCollection`](resultscollection.md) — A protocol representing a collection of returned items with support for sectioning.
- [`OpensIntent`](opensintent.md) — A result type that indicates your app intent returns another app intent.
