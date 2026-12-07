---
title: "MKLookAroundViewController"
path: /documentation/mapkit/mklookaroundviewcontroller
url: https://developer.apple.com/documentation/mapkit/mklookaroundviewcontroller
kind: class
module: MapKit
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, visionOS 1.0+"
---

# MKLookAroundViewController

*Class*

A class that manages the presentation and display of a LookAround view.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, visionOS 1.0+

```swift
class MKLookAroundViewController
```

## Topics

### Creating a LookAround controller

- [`init(coder:)`](mklookaroundviewcontroller/init(coder_)~4dd5ba.md) — Creates a new LookAround view controller object from a coder object provided by a storyboard or nib file.
- [`init(nibName:bundle:)`](mklookaroundviewcontroller/init(nibname_bundle_)~3e537b.md) — Creates a new LookAround view controller from the specified nib and bundle.
- [`init(scene:)`](mklookaroundviewcontroller/init(scene_)~92049d.md) — Creates a new LookAround view controller with the specified scene.

### Customizing the LookAround display

- [`isNavigationEnabled`](mklookaroundviewcontroller/isnavigationenabled.md) — A Boolean value that indicates whether the map’s navigation controls are visible.
- [`pointOfInterestFilter`](mklookaroundviewcontroller/pointofinterestfilter.md) — The filter used to determine the points of interest shown on the map.
- [`showsRoadLabels`](mklookaroundviewcontroller/showsroadlabels.md) — A Boolean value that indicates whether the map display road labels.
- [`badgePosition`](mklookaroundviewcontroller/badgeposition.md) — A value that indicates the badge’s position on the LookAround view.
- [`MKLookAroundBadgePosition`](mklookaroundbadgeposition.md) — Constants that control the position of badges on LookAround views.

### Interacting with the controller

- [`delegate`](mklookaroundviewcontroller/delegate.md) — An object you provide to receive events related to the user’s interaction with the LookAround view controller.
- [`MKLookAroundViewControllerDelegate`](mklookaroundviewcontrollerdelegate.md) — Methods you implement to respond to changes in the LookAround view controller.

### Accessing the scene

- [`scene`](mklookaroundviewcontroller/scene.md) — The LookAround scene.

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
- [`NSSecureCoding`](../foundation/nssecurecoding.md) — A protocol that enables encoding and decoding in a manner that is robust against object substitution attacks.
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

## See Also

### Exploring at street level

- [`MKLookAroundScene`](mklookaroundscene.md) — A utility class that encapsulates information the framework requires to retrieve and display a specific Look Around location’s imagery.
- [`MKLookAroundSceneRequest`](mklookaroundscenerequest.md) — A class you use to request a LookAround scene at the location you specify.
- [`MKLookAroundSnapshotter`](mklookaroundsnapshotter.md) — A utility class that you use to create a static image from a LookAround scene.
