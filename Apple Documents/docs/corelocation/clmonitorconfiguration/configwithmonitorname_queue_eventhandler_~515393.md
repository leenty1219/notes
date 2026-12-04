---
title: "configWithMonitorName:queue:eventHandler:"
path: /documentation/corelocation/clmonitorconfiguration/configwithmonitorname:queue:eventhandler:
url: https://developer.apple.com/documentation/corelocation/clmonitorconfiguration/configwithmonitorname:queue:eventhandler:
kind: method
module: Core Location
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+"
---

# configWithMonitorName:queue:eventHandler:

*Type Method*

Creates a location monitor instance with the name, dispatch queue, and event handler you specify.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+

```occ
+ (CLMonitorConfiguration *) configWithMonitorName:(NSString *) name queue:(dispatch_queue_t) queue eventHandler:(void (^)(CLMonitor *monitor, CLMonitoringEvent *event)) eventHandler;
```
