---
title: "CNContactViewController"
path: /documentation/contactsui/cncontactviewcontroller
url: https://developer.apple.com/documentation/contactsui/cncontactviewcontroller
kind: class
module: Contacts UI
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+"
---

# CNContactViewController

*Class*

A view controller that displays a new, unknown, or existing contact.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+

```swift
class CNContactViewController
```

## Overview

Present a `CNContactViewController` object when you want to display information about one of the user’s contacts. At creation time, you specify the type of contact you want to display: new, unknown, or existing.

## Topics

### Creating the Contact Viewer

- [`init(for:)`](cncontactviewcontroller/init(for_)~a03a81.md) — Initializes a view controller for an existing contact.
- [`init(forContact:)`](cncontactviewcontroller/init(forcontact_)~6efb19.md) — Initializes a view controller for an existing contact.
- [`init(forUnknownContact:)`](cncontactviewcontroller/init(forunknowncontact_)~451dda.md) — Initializes a view controller for an unknown contact.
- [`init(forNewContact:)`](cncontactviewcontroller/init(fornewcontact_)~89c184.md) — Initializes a view controller for a new contact.

### Handling Interactions with the Interface

- [`delegate`](cncontactviewcontroller/delegate.md) — The delegate to be notified.
- [`CNContactViewControllerDelegate`](cncontactviewcontrollerdelegate.md) — Methods you use to respond to user interactions with a contact view controller.

### Required Keys

- [`descriptorForRequiredKeys()`](cncontactviewcontroller/descriptorforrequiredkeys().md) — Returns the descriptor for all the keys that must be fetched on the contact before setting it on the view controller.

### Displaying Contact Properties

- [`contact`](cncontactviewcontroller/contact.md) — The contact being displayed.
- [`alternateName`](cncontactviewcontroller/alternatename.md) — The name to use if the contact has no display name.
- [`message`](cncontactviewcontroller/message.md) — The message displayed under the name of the contact.
- [`displayedPropertyKeys`](cncontactviewcontroller/displayedpropertykeys.md) — The contact property keys to display.

### Configuring the Contact’s Relationships

- [`parentGroup`](cncontactviewcontroller/parentgroup.md) — The group in which to add a new contact.
- [`parentContainer`](cncontactviewcontroller/parentcontainer.md) — The container in which to add a new contact.

### Contact Store

- [`contactStore`](cncontactviewcontroller/contactstore.md) — The contact store from which the contact was fetched or to which it will be saved.

### Customizing Contact Card

- [`allowsEditing`](cncontactviewcontroller/allowsediting.md) — Determines whether the user can edit the contact’s information.
- [`allowsActions`](cncontactviewcontroller/allowsactions.md) — Determines whether to display buttons for actions such as sending a text message or initiating a FaceTime call.
- [`shouldShowLinkedContacts`](cncontactviewcontroller/shouldshowlinkedcontacts.md) — Determines whether to display data from contacts that are linked to the contact being displayed.

### Highlighting a Property

- [`highlightProperty(withKey:identifier:)`](cncontactviewcontroller/highlightproperty(withkey_identifier_)~08aa93.md) — Highlights the property of the contact being displayed.

## Relationships

### Inherits From

- [`NSViewController`](../appkit/nsviewcontroller.md) — A controller that manages a view, typically loaded from a nib file.
- [`UIViewController`](../uikit/uiviewcontroller.md) — An object that manages a view hierarchy for your UIKit app.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSCoding`](../foundation/nscoding.md) — A protocol that enables an object to be encoded and decoded for archiving and distribution.
- [`NSEditor`](../appkit/nseditor.md)
- [`NSExtensionRequestHandling`](../foundation/nsextensionrequesthandling.md) — The interface an app extension uses to respond to a request from a host app.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`NSSeguePerforming`](../appkit/nssegueperforming.md) — A set of methods that support the mediation of a custom segue.
- [`NSStandardKeyBindingResponding`](../appkit/nsstandardkeybindingresponding.md) — Methods that responder subclasses implement to support key binding commands, such as inserting tabs and newlines, or moving the insertion point.
- [`NSTouchBarProvider`](../appkit/nstouchbarprovider.md) — A protocol that an object adopts to create a bar object in your app.
- [`NSUserActivityRestoring`](../appkit/nsuseractivityrestoring.md) — A protocol that marks classes to restore the state of your app to continue a user activity.
- [`NSUserInterfaceItemIdentification`](../appkit/nsuserinterfaceitemidentification.md) — A set of methods used to associate a unique identifier with objects in your user interface.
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
