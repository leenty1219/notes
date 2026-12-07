---
title: "ASAuthorizationAppleIDButton"
path: /documentation/authenticationservices/asauthorizationappleidbutton
url: https://developer.apple.com/documentation/authenticationservices/asauthorizationappleidbutton
kind: class
module: Authentication Services
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+"
---

# ASAuthorizationAppleIDButton

*Class*

A control you add to your interface that enables users to initiate the Sign In with Apple flow.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+

```swift
class ASAuthorizationAppleIDButton
```

## Overview

Choose one of the built-in button styles and types, and change the corner radius of the button by setting the [`cornerRadius`](asauthorizationappleidbutton/cornerradius.md) property, but don’t otherwise modify the style of the button. Don’t use an Apple ID authorization button for any purpose other than to initiate the Sign In with Apple flow.

After the user taps the button, create a request using the provider, and then use an instance of [`ASAuthorizationController`](asauthorizationcontroller.md) to execute the request.

For more information about which Sign in with Apple buttons are available on different Apple platforms, see [Displaying Sign in with Apple buttons in your app](../signinwithapple/displaying-sign-in-with-apple-buttons-in-your-app.md).

## Topics

### Initializers

- [`init(authorizationButtonType:authorizationButtonStyle:)`](asauthorizationappleidbutton/init(authorizationbuttontype_authorizationbuttonstyle_)~acfe4d.md) — Creates a new Sign In with Apple authorization button with the given type and style.
- [`init(type:style:)`](asauthorizationappleidbutton/init(type_style_)~3ed19a.md) — Creates a new Sign In with Apple authorization button with the given type and style.

### Styling the Button

- [`cornerRadius`](asauthorizationappleidbutton/cornerradius.md) — The radius, in points, for the rounded corners on the Apple ID sign-in button.
- [`ASAuthorizationAppleIDButton.Style`](asauthorizationappleidbutton/style.md) — A style for the authorization button.
- [`ASAuthorizationAppleIDButton.ButtonType`](asauthorizationappleidbutton/buttontype.md) — A type for the authorization button.

## Relationships

### Inherits From

- [`NSControl`](../appkit/nscontrol.md) — A specialized view, such as a button or text field, that notifies your app of relevant events using the target-action design pattern.
- [`UIControl`](../uikit/uicontrol.md) — The base class for controls, which are visual elements that convey a specific action or intention in response to user interactions.

### Conforms To

- [`CALayerDelegate`](../quartzcore/calayerdelegate.md) — Methods your app can implement to respond to layer-related events.
- [`CLBodyIdentifiable`](../corelocation/clbodyidentifiable.md) — A type that identifies a physical body or view for heading calculations.
- [`CMBodyIdentifiable`](../coremotion/cmbodyidentifiable.md) — A type that identifies a physical body or view for device-motion calculations.
- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSAccessibilityButton`](../appkit/nsaccessibilitybutton.md) — A role-based protocol that declares the minimum interface necessary for an accessibility element to act as a button.
- [`NSAccessibilityElementProtocol`](../appkit/nsaccessibilityelementprotocol.md) — A role-based protocol that declares the minimum interface necessary to interact with an assistive app.
- [`NSAccessibilityProtocol`](../appkit/nsaccessibilityprotocol.md) — The complete list of properties and methods for accessible elements.
- [`NSAnimatablePropertyContainer`](../appkit/nsanimatablepropertycontainer.md) — A set of methods that defines a way to add animation to an existing class with a minimum of API impact.
- [`NSAppearanceCustomization`](../appkit/nsappearancecustomization.md) — A set of methods for getting and setting the appearance attributes of a view.
- [`NSCoding`](../foundation/nscoding.md) — A protocol that enables an object to be encoded and decoded for archiving and distribution.
- [`NSDraggingDestination`](../appkit/nsdraggingdestination.md) — A set of methods that the destination object (or recipient) of a dragged image must implement.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`NSStandardKeyBindingResponding`](../appkit/nsstandardkeybindingresponding.md) — Methods that responder subclasses implement to support key binding commands, such as inserting tabs and newlines, or moving the insertion point.
- [`NSTouchBarProvider`](../appkit/nstouchbarprovider.md) — A protocol that an object adopts to create a bar object in your app.
- [`NSUserActivityRestoring`](../appkit/nsuseractivityrestoring.md) — A protocol that marks classes to restore the state of your app to continue a user activity.
- [`NSUserInterfaceItemIdentification`](../appkit/nsuserinterfaceitemidentification.md) — A set of methods used to associate a unique identifier with objects in your user interface.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
- [`UIAccessibilityIdentification`](../uikit/uiaccessibilityidentification.md) — Methods that associate a unique identifier with elements in your user interface.
- [`UIActivityItemsConfigurationProviding`](../uikit/uiactivityitemsconfigurationproviding.md) — An interface that provides a source for shareable content to fulfill user requests to share current content.
- [`UIAppearance`](../uikit/uiappearance.md) — A collection of methods that gives you access to the appearance proxy for a class.
- [`UIAppearanceContainer`](../uikit/uiappearancecontainer.md) — A protocol that a class must adopt to allow appearance customization using the [`UIAppearance`](../uikit/uiappearance.md) API.
- [`UIContextMenuInteractionDelegate`](../uikit/uicontextmenuinteractiondelegate.md) — The methods for providing the set of actions to perform on your content, and for customizing the preview of that content.
- [`UICoordinateSpace`](../uikit/uicoordinatespace.md) — A set of methods for converting between different frames of reference on a screen.
- [`UIDynamicItem`](../uikit/uidynamicitem.md) — A set of methods that can make a custom object eligible to participate in UIKit Dynamics.
- [`UIFocusEnvironment`](../uikit/uifocusenvironment.md) — A set of methods that define the focus behavior for a branch of the view hierarchy.
- [`UIFocusItem`](../uikit/uifocusitem.md) — An object that can become focused.
- [`UIFocusItemContainer`](../uikit/uifocusitemcontainer.md) — The container responsible for providing geometric context to focus items within a given focus environment.
- [`UILargeContentViewerItem`](../uikit/uilargecontentvieweritem.md) — Methods that provide details about how to display your custom content in the large content viewer.
- [`UIPasteConfigurationSupporting`](../uikit/uipasteconfigurationsupporting.md) — The interface that determines whether a responder object supports paste configuration.
- [`UIPopoverPresentationControllerSourceItem`](../uikit/uipopoverpresentationcontrollersourceitem.md) — A type that can be an anchor for a popover presentation controller.
- [`UIResponderStandardEditActions`](../uikit/uiresponderstandardeditactions.md) — A set of standard methods that apps can adopt to support editing.
- [`UITraitChangeObservable`](../uikit/uitraitchangeobservable-67e94.md) — A type that calls your code in reaction to changes in the trait environment.
- [`UITraitEnvironment`](../uikit/uitraitenvironment.md) — A set of methods that makes the iOS interface environment available to your app.
- [`UIUserActivityRestoring`](../uikit/uiuseractivityrestoring.md) — The protocol you adopt to restore an object’s state from a user activity.

## See Also

### Offering Sign In with Apple

- [`WKInterfaceAuthorizationAppleIDButton`](../watchkit/wkinterfaceauthorizationappleidbutton.md) — A button that you can use to trigger a Sign in with Apple request.
