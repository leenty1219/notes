---
title: "SFSafariViewController"
path: /documentation/safariservices/sfsafariviewcontroller
url: https://developer.apple.com/documentation/safariservices/sfsafariviewcontroller
kind: class
module: Safari Services
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, visionOS 1.0+"
---

# SFSafariViewController

*Class*

An object that provides a visible standard interface for browsing the web.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, visionOS 1.0+

```swift
class SFSafariViewController
```

## Overview

An [`SFSafariViewController`](sfsafariviewcontroller.md) object presents a self-contained web interface inside your app. Present this view controller to let people view websites from anywhere on the internet without leaving your app. The web interface supports Safari features such as Reader, AutoFill, Fraudulent Website Warning, and content blocking. Interactions with the web interface aren’t visible to your app, and you can’t access AutoFill data, browsing history, or website data. You don’t need to secure data between your app and Safari. To share data between your app and Safari, use [`ASWebAuthenticationSession`](../authenticationservices/aswebauthenticationsession.md) instead.

Present an [`SFSafariViewController`](sfsafariviewcontroller.md) when you don’t need to customize or interact with the web content. After you present the content, interactions with the web content occur solely within the view controller. When the person dismisses the view controller, control returns to your app’s interface. If you need to customize the controls of the web interface, or you want to interact with content in that interface, display the content using a [`WKWebView`](../webkit/wkwebview.md) object instead.

> **Important**
>
>  In accordance with [App Store Review Guidelines](https://developer.apple.com/app-store/review/guidelines/), when you present this view controller, it must visibly present information to users. You may not hide or obscure the view controller behind other views or layers. Additionally, you may not use [`SFSafariViewController`](sfsafariviewcontroller.md) to track users without their knowledge and consent.

UI features include the following:

- A read-only address field with a security indicator and a Reader button
- An Action button that invokes an activity view controller offering custom services from your app and activities, such as messaging, from the system and other extensions
- A Done button, back and forward navigation buttons, and a button to open the page directly in Safari
- Peek and Pop for links and detected data using 3D Touch

When a person peeks and pops a link in [`SFSafariViewController`](sfsafariviewcontroller.md), the view controller loads and displays the link destination. When a person peeks and pops a link in a [`WKWebView`](../webkit/wkwebview.md) class, the web view opens the link in Safari by default.

### Presenting the view controller in your interface

Present a [`SFSafariViewController`](sfsafariviewcontroller.md) modally using the [`present(_:animated:completion:)`](../uikit/uiviewcontroller/present(__animated_completion_)~89a6df.md) method and the default presentation style. The view controller animates into position and provides an optimized full-screen experience for web browsing. It also supports intuitive and expected gestures for returning to your app’s content. For example, the view controller’s leading-edge swipe gesture automatically switches between navigating to the previous page in the browsing history and dismissing the view controller.

To create a more lightweight browsing experience, change the presentation style to [`UIModalPresentationStyle.formSheet`](../uikit/uimodalpresentationstyle/formsheet.md) or [`UIModalPresentationStyle.pageSheet`](../uikit/uimodalpresentationstyle/pagesheet.md). You might use this approach to display terms of service or support documentation. Don’t use these presentation styles to display content from websites.

> **Important**
>
>  Don’t embed an [`SFSafariViewController`](sfsafariviewcontroller.md) as a child view controller in your app, or include it in your view controller hierarchy. Always present it modally using the [`present(_:animated:completion:)`](../uikit/uiviewcontroller/present(__animated_completion_)~89a6df.md) method.

[`SFSafariViewController`](sfsafariviewcontroller.md) supplies a custom transitioning delegate to manage its presentation and transition animations. The custom delegate is recommended, but you can remove it if you prefer the default modal transition behavior. To remove the delegate, assign a new value to the view controller’s [`transitioningDelegate`](../uikit/uiviewcontroller/transitioningdelegate.md) property. The object you assign to this property must adopt the [`UIViewControllerTransitioningDelegate`](../uikit/uiviewcontrollertransitioningdelegate.md) protocol but doesn’t need to implement any methods of that protocol.

When building apps to support multiple platforms, be aware of behavior differences when presenting an [`SFSafariViewController`](sfsafariviewcontroller.md) from your UI. In Mac apps built with Mac Catalyst, and in compatible iPad and iPhone apps running in visionOS, showing an [`SFSafariViewController`](sfsafariviewcontroller.md) opens the web content in the default web browser instead. In visionOS, you can use [`SFSafariViewController`](sfsafariviewcontroller.md) to support context menu previews for links, but don’t use it to open a URL. The view controller displays a preview of the link content but redirects the URL to the default web browser if someone opens it. Instead of showing the view controller in visionOS, modify your experience to open the URL using an `OpenURLAction` in SwiftUI or the [`open(_:options:completionHandler:)`](../uikit/uiapplication/open(__options_completionhandler_)~873b3b.md) method of [`UIApplication`](../uikit/uiapplication.md) instead.

### Measuring ad taps with Private Click Measurement (PCM)

When you navigate to a webpage in `SFSafariViewController` after a person taps an ad in your app, measure conversions on the website in a privacy-preserving way with Private Click Measurement (PCM).

Add a [`UIEventAttributionView`](../uikit/uieventattributionview.md) subview to the ad view or control in order to measure taps. When a person taps the ad, follow these steps to configure an [`SFSafariViewController`](sfsafariviewcontroller.md) instance to use Private Click Measurement for the tap:

1. Create and configure a [`UIEventAttribution`](../uikit/uieventattribution.md) object with attribution data.
2. Assign the object to the [`eventAttribution`](sfsafariviewcontroller/configuration-swift.class/eventattribution.md) property of an [`SFSafariViewController.Configuration`](sfsafariviewcontroller/configuration-swift.class.md) object.
3. Initialize an [`SFSafariViewController`](sfsafariviewcontroller.md) object with the configuration object, and present it. [`SFSafariViewController`](sfsafariviewcontroller.md) validates that a tap on a [`UIEventAttributionView`](../uikit/uieventattributionview.md) initiated the navigation to the webpage. If not, it discards the attribution data.

If the external website reports a conversion, [`SFSafariViewController`](sfsafariviewcontroller.md) forwards the attribution report to the specified remote server.

For more information on the proposed PCM web standard, see [Introducing Private Click Measurement](https://webkit.org/blog/11529/introducing-private-click-measurement-pcm/) and [Private Click Measurement Draft Community Group Report](https://privacycg.github.io/private-click-measurement/).

## Topics

### Creating a View Controller

- [`init(url:configuration:)`](sfsafariviewcontroller/init(url_configuration_)-305vl~95fc1b.md) — Initializes and configures a Safari view controller that loads the specified URL.
- [`SFSafariViewController.Configuration`](sfsafariviewcontroller/configuration-swift.class.md) — A configuration object that defines how a Safari view controller should be initialized.
- [`init(url:)`](sfsafariviewcontroller/init(url_)-5kpkn~12d376.md) — Initializes a Safari view controller that loads the specified URL.
- [`init(url:entersReaderIfAvailable:)`](sfsafariviewcontroller/init(url_entersreaderifavailable_)-3aatz~7179b5.md) — Initializes a Safari view controller that will load the specified URL, entering Reader mode if Reader mode is requested and available. *(deprecated)*

### Responding to View Controller Interaction

- [`delegate`](sfsafariviewcontroller/delegate.md) — An object that provides behavior for the Safari view controller’s Done and Action buttons.
- [`SFSafariViewControllerDelegate`](sfsafariviewcontrollerdelegate.md) — A protocol used to implement custom event handling for a Safari view controller.

### Configuring the View Controller

- [`configuration`](sfsafariviewcontroller/configuration-swift.property.md) — A copy of the Safari view controller’s initialized configuration.
- [`dismissButtonStyle`](sfsafariviewcontroller/dismissbuttonstyle-swift.property.md) — The style of dismiss button to use in the navigation bar to close the Safari view controller.
- [`SFSafariViewController.DismissButtonStyle`](sfsafariviewcontroller/dismissbuttonstyle-swift.enum.md)
- [`preferredBarTintColor`](sfsafariviewcontroller/preferredbartintcolor.md) — The color to tint the background of the navigation bar and the toolbar. *(deprecated)*
- [`preferredControlTintColor`](sfsafariviewcontroller/preferredcontroltintcolor.md) — The color to tint the control buttons on the navigation bar and the toolbar. *(deprecated)*

### Type Methods

- [`prewarmConnections(to:)`](sfsafariviewcontroller/prewarmconnections(to_)~9f77e6.md)

### Classes

- [`SFSafariViewController.ActivityButton`](sfsafariviewcontroller/activitybutton.md)
- [`SFSafariViewController.DataStore`](sfsafariviewcontroller/datastore.md)
- [`SFSafariViewController.PrewarmingToken`](sfsafariviewcontroller/prewarmingtoken.md)

### Initializers

- [`init(URL:)`](sfsafariviewcontroller/init(url_)-3wyoq~73adba.md)
- [`init(URL:configuration:)`](sfsafariviewcontroller/init(url_configuration_)-1wubj~222708.md)
- [`init(URL:entersReaderIfAvailable:)`](sfsafariviewcontroller/init(url_entersreaderifavailable_)-6ob1w~c867a3.md) *(deprecated)*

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

### Safari content in your app

- [Importing data exported from Safari](importing-data-exported-from-safari.md) — Transfer bookmarks, saved passwords, and other information between browsers.
- [`SFAuthenticationSession.CompletionHandler`](sfauthenticationsession/completionhandler.md) — The completion handler for an authentication session when the user cancels or finishes the login.
- [`SFSafariSettings`](sfsafarisettings.md) — A class that provides your app access to several of Safari’s settings options.
