---
title: "EKCalendarChooser"
path: /documentation/eventkitui/ekcalendarchooser
url: https://developer.apple.com/documentation/eventkitui/ekcalendarchooser
kind: class
module: EventKit UI
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.0+, visionOS 1.0+"
---

# EKCalendarChooser

*Class*

A view controller for determining whether a user may select one or more calendars.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.0+, visionOS 1.0+

```swift
class EKCalendarChooser
```

## Overview

Use the calendar chooser view controller to allow users to select one or more calendars when creating or editing a calendar event. The calendar chooser also lets you specify whether to display all calendars, or only those that may be written to. The view controller can be pushed on a navigation stack or presented modally.

Use a delegate that conforms to [`EKCalendarChooserDelegate`](ekcalendarchooserdelegate.md) to receive callbacks when the user selects calendars or cancels an operation.

## Topics

### Initializing Calendar Choosers

- [`init(selectionStyle:displayStyle:eventStore:)`](ekcalendarchooser/init(selectionstyle_displaystyle_eventstore_)~f812a9.md) — Initializes a newly created calendar chooser.
- [`init(selectionStyle:displayStyle:entityType:eventStore:)`](ekcalendarchooser/init(selectionstyle_displaystyle_entitytype_eventstore_)~75ab9b.md) — Initializes a newly created calendar chooser for a specific entity type.

### Managing Calendar Selection

- [`delegate`](ekcalendarchooser/delegate.md) — The calendar chooser’s delegate.
- [`EKCalendarChooserDelegate`](ekcalendarchooserdelegate.md) — Methods a calendar chooser’s delegate may use to receive notifications.

### Selecting a Calendar Type

- [`selectedCalendars`](ekcalendarchooser/selectedcalendars.md) — The calendars selected by the user.
- [`selectionStyle`](ekcalendarchooser/selectionstyle.md) — Determines whether to allow selection of multiple calendars.
- [`EKCalendarChooserSelectionStyle`](ekcalendarchooserselectionstyle.md) — Indicates whether users may select a single calendar, or multiple calendars.
- [`EKCalendarChooserDisplayStyle`](ekcalendarchooserdisplaystyle.md) — Indicates whether to display all calendars or writable calendars only.

### Changing the Appearance

- [`showsCancelButton`](ekcalendarchooser/showscancelbutton.md) — A Boolean that determines whether to display a Cancel button.
- [`showsDoneButton`](ekcalendarchooser/showsdonebutton.md) — A Boolean that determines whether to display a Done button.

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
