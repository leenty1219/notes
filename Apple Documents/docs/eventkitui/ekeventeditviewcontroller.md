---
title: "EKEventEditViewController"
path: /documentation/eventkitui/ekeventeditviewcontroller
url: https://developer.apple.com/documentation/eventkitui/ekeventeditviewcontroller
kind: class
module: EventKit UI
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, visionOS 1.0+"
---

# EKEventEditViewController

*Class*

A view controller for creating, editing, and deleting calendar events.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, visionOS 1.0+

```swift
class EKEventEditViewController
```

## Overview

Presented modally, the event edit view controller provides a way for users to add new events, as well as edit or delete events from their calendar. New events are added to the user’s default calendar unless they choose another calendar in the UI.

The controller includes delegates to receive a notification when the user saves an edit or deletes an event, or cancels from an edit session. The delegate must conform to [`EKEventEditViewDelegate`](ekeventeditviewdelegate.md).

## Topics

### Managing the Event Editing Interface

- [`editViewDelegate`](ekeventeditviewcontroller/editviewdelegate.md) — The delegate to notify when editing an event.
- [`EKEventEditViewDelegate`](ekeventeditviewdelegate.md) — A notification sent to the delegate when the user finishes editing an event.

### Creating and Saving Events

- [`event`](ekeventeditviewcontroller/event.md) — The event the user creates or edits using this view controller.
- [`eventStore`](ekeventeditviewcontroller/eventstore.md) — The event store used to save the event.

### Canceling Edits to Events

- [`cancelEditing()`](ekeventeditviewcontroller/cancelediting().md) — Ends the editing session and discards any changes that were made to the event.

## Relationships

### Inherits From

- [`UINavigationController`](../uikit/uinavigationcontroller.md) — A container view controller that defines a stack-based scheme for navigating hierarchical content.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSCoding`](../foundation/nscoding.md) — A protocol that enables an object to be encoded and decoded for archiving and distribution.
- [`NSExtensionRequestHandling`](../foundation/nsextensionrequesthandling.md) — The interface an app extension uses to respond to a request from a host app.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`NSTouchBarProvider`](../appkit/nstouchbarprovider.md) — A protocol that an object adopts to create a bar object in your app.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
- [`UIActivityItemsConfigurationProviding`](../uikit/uiactivityitemsconfigurationproviding.md) — An interface that provides a source for shareable content to fulfill user requests to share current content.
- [`UIAppearanceContainer`](../uikit/uiappearancecontainer.md) — A protocol that a class must adopt to allow appearance customization using the [`UIAppearance`](../uikit/uiappearance.md) API.
- [`UIContentContainer`](../uikit/uicontentcontainer.md) — A set of methods for adapting the contents of your view controllers to size and trait changes.
- [`UIFocusEnvironment`](../uikit/uifocusenvironment.md) — A set of methods that define the focus behavior for a branch of the view hierarchy.
- [`UIPasteConfigurationSupporting`](../uikit/uipasteconfigurationsupporting.md) — The interface that determines whether a responder object supports paste configuration.
- [`UIResponderStandardEditActions`](../uikit/uiresponderstandardeditactions.md) — A set of standard methods that apps can adopt to support editing.
- [`UIStateRestoring`](../uikit/uistaterestoring.md) — Methods for adding objects to your state restoration archives.
- [`UITraitChangeObservable`](../uikit/uitraitchangeobservable-67e94.md) — A type that calls your code in reaction to changes in the trait environment.
- [`UITraitEnvironment`](../uikit/uitraitenvironment.md) — A set of methods that makes the iOS interface environment available to your app.
- [`UIUserActivityRestoring`](../uikit/uiuseractivityrestoring.md) — The protocol you adopt to restore an object’s state from a user activity.
