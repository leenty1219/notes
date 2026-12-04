---
title: "EKEventViewController"
path: /documentation/eventkitui/ekeventviewcontroller
url: https://developer.apple.com/documentation/eventkitui/ekeventviewcontroller
kind: class
module: EventKit UI
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, visionOS 1.0+"
---

# EKEventViewController

*Class*

A view controller for displaying existing calendar and reminder events, and for optionally editing those events.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, visionOS 1.0+

```swift
class EKEventViewController
```

## Overview

The event view controller’s primary purpose is to present to the user a modal display containing the details of a calendar event. The view controller lets you set whether users may edit an event and, if the event is an invitation and the organizer is not the user, you can decide whether to show a preview of the event.

The event view controller includes delegates used to receive a notification when closing the view controller. The delegate must conform to the [`EKEventViewDelegate`](ekeventviewdelegate.md) protocol.

## Topics

### Dismissing the Event Interface

- [`delegate`](ekeventviewcontroller/delegate.md) — The event view controller’s delegate.
- [`EKEventViewDelegate`](ekeventviewdelegate.md) — Delegates used to display details for calendar events.

### Getting and Setting the Event

- [`event`](ekeventviewcontroller/event.md) — The event this view controller displays to the user.

### Displaying and Editing Event Previews

- [`allowsCalendarPreview`](ekeventviewcontroller/allowscalendarpreview.md) — A Boolean that determines whether the user can preview the event in a calendar day.
- [`allowsEditing`](ekeventviewcontroller/allowsediting.md) — A Boolean that determines whether the user may edit the event.

## Relationships

### Inherits From

- [`UIViewController`](../uikit/uiviewcontroller.md) — An object that manages a view hierarchy for your UIKit app.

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
