---
title: "WebPlugIn"
path: /documentation/objectivec/webplugin
url: https://developer.apple.com/documentation/objectivec/webplugin
kind: collectionGroup
module: Objective-C Runtime
---

# WebPlugIn

*API Collection*

The `WebPlugIn` informal protocol defines methods that enable interaction between an application using the WebKit framework and any WebKit-based plug-ins it may use.

## Topics

### Accessing the Scripting Environment

- [`objectForWebScript`](nsobject-swift.class/objectforwebscript.md) — Returns an object that exposes the plug-in’s scripting interface.

### Using Plug-in State Information

- [`webPlugInSetIsSelected(_:)`](nsobject-swift.class/webpluginsetisselected(__)~ff3d27.md) — Controls plug-in behavior based on its selection.

### Controlling the Plug-in

- [`webPlugInDestroy()`](nsobject-swift.class/webplugindestroy().md) — Prepares the plug-in for deallocation.
- [`webPlugInInitialize()`](nsobject-swift.class/webplugininitialize().md) — Initializes the plug-in.
- [`webPlugInStart()`](nsobject-swift.class/webpluginstart().md) — Tells the plug-in to start normal operation.
- [`webPlugInStop()`](nsobject-swift.class/webpluginstop().md) — Tells the plug-in to stop normal operation.

### Main resource messages

- [`webPlugInMainResourceDidFailWithError(_:)`](nsobject-swift.class/webpluginmainresourcedidfailwitherror(__)~5593f2.md) — Invoked when an error occurs loading the main resource.
- [`webPlugInMainResourceDidFinishLoading()`](nsobject-swift.class/webpluginmainresourcedidfinishloading().md) — Invoked when the connection successfully finishes loading data.
- [`webPlugInMainResourceDidReceive(_:)`](nsobject-swift.class/webpluginmainresourcedidreceive(__)-5b6f6~fb663f.md) — Invoked when the connection loads data incrementally.
- [`webPlugInMainResourceDidReceive(_:)`](nsobject-swift.class/webpluginmainresourcedidreceive(__)-6x7b9~3df967.md) — Invoked when the connection receives sufficient data to construct the URL response for its request.

## See Also

### Interacting with Web Plug-ins

- [WebPlugInContainer](webplugincontainer.md) — `WebPlugInContainer` is an informal protocol that enables a plug-in to send messages to the application.
