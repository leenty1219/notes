---
title: "CNContactPickerViewController"
path: /documentation/contactsui/cncontactpickerviewcontroller
url: https://developer.apple.com/documentation/contactsui/cncontactpickerviewcontroller
kind: class
module: Contacts UI
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, visionOS 1.0+"
---

# CNContactPickerViewController

*Class*

A view controller that displays an interface for picking contacts.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, visionOS 1.0+

```swift
class CNContactPickerViewController
```

## Overview

A [`CNContactPickerViewController`](cncontactpickerviewcontroller.md) allows the user to select one or more contacts (or their properties) from the list of contacts displayed in the contact view controller ([`CNContactViewController`](cncontactviewcontroller.md)). The picker supports both single selection and multiselection of the contacts. The app using contact picker view does not need access to the user’s contacts and the user will not be prompted for “grant permission” access. The app has access only to the user’s final selection.

There are predefined predicates in this class that let you control the user selection of the contact. Changing the predicates only take effect before the view is presented.

## Topics

### Displaying Contacts Properties

- [`displayedPropertyKeys`](cncontactpickerviewcontroller/displayedpropertykeys.md) — The [`CNContact`](../contacts/cncontact.md) property keys to display in the contact detail card.

### Responding to User Interactions

- [`delegate`](cncontactpickerviewcontroller/delegate.md) — The delegate to be notified when the user selects a contact or a property.
- [`CNContactPickerDelegate`](cncontactpickerdelegate.md) — The methods that you implement to respond to contact-picker user events.

### Predicates For Selecting Contacts

- [`predicateForEnablingContact`](cncontactpickerviewcontroller/predicateforenablingcontact.md) — A predicate to determine the contact selectability in the list of contacts.
- [`predicateForSelectionOfContact`](cncontactpickerviewcontroller/predicateforselectionofcontact.md) — A predicate to control the return of the selected contact.
- [`predicateForSelectionOfProperty`](cncontactpickerviewcontroller/predicateforselectionofproperty.md) — A predicate to control the properties of the selected contact.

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

## See Also

### Contact pickers

- [`CNContactPicker`](cncontactpicker.md) — A popover-based interface for selecting a contact.
