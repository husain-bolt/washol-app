#import <Foundation/Foundation.h>
#import <CoreLocation/CoreLocation.h>
#import <UserNotifications/UserNotifications.h>
#import <AppKit/AppKit.h>
#import <ServiceManagement/ServiceManagement.h>

// Query by default. Only an explicit user action registers or unregisters the app.
int washol_login(int action) {
    @autoreleasepool {
        if (!NSBundle.mainBundle.bundleIdentifier) return -1;
        SMAppService *service = SMAppService.mainAppService;
        NSError *error = nil;
        if (action == 1 && (service.status == SMAppServiceStatusNotRegistered ||
                            service.status == SMAppServiceStatusNotFound)) {
            [service registerAndReturnError:&error];
        } else if (action == 0 && (service.status == SMAppServiceStatusEnabled ||
                                   service.status == SMAppServiceStatusRequiresApproval)) {
            [service unregisterAndReturnError:&error];
        }
        if (error) {
            fprintf(stderr, "Washol login error=%ld\n", (long)error.code);
            return -1;
        }
        switch (service.status) {
            case SMAppServiceStatusEnabled: return 1;
            case SMAppServiceStatusNotFound:
            case SMAppServiceStatusNotRegistered: return 0;
            case SMAppServiceStatusRequiresApproval: return 2;
            default: return -1;
        }
    }
}

void washol_login_settings(void) {
    [SMAppService openSystemSettingsLoginItems];
}

void washol_watch_wake(void (*refresh)(void)) {
    [NSWorkspace.sharedWorkspace.notificationCenter addObserverForName:NSWorkspaceDidWakeNotification
        object:nil queue:NSOperationQueue.mainQueue usingBlock:^(NSNotification *note){ (void)note; refresh(); }];
    [NSNotificationCenter.defaultCenter addObserverForName:NSSystemTimeZoneDidChangeNotification
        object:nil queue:NSOperationQueue.mainQueue usingBlock:^(NSNotification *note){ (void)note; refresh(); }];
}

// Core Location runs on the main run loop. Only the Rust worker waits for it.
@interface WasholLocator : NSObject <CLLocationManagerDelegate>
@property(nonatomic,strong) CLLocationManager *manager;
@property(nonatomic,strong) CLGeocoder *geocoder;
@property(nonatomic) BOOL interactive;
@property(nonatomic,copy) void (^finish)(NSDictionary *);
@end

@implementation WasholLocator
- (void)locationManagerDidChangeAuthorization:(CLLocationManager *)manager {
#ifdef WASHOL_LOCAL
    if ([NSProcessInfo.processInfo.arguments containsObject:@"--test-location"])
        fprintf(stderr, "Washol location-authorization=%d\n", (int)manager.authorizationStatus);
#endif
    switch (manager.authorizationStatus) {
        case kCLAuthorizationStatusNotDetermined:
            if (self.interactive) [manager requestWhenInUseAuthorization];
            else if (self.finish) self.finish(nil);
            break;
        case kCLAuthorizationStatusDenied:
        case kCLAuthorizationStatusRestricted: if (self.finish) self.finish(nil); break;
        default: [manager requestLocation];
    }
}
- (void)locationManager:(CLLocationManager *)manager didFailWithError:(NSError *)error {
#ifdef WASHOL_LOCAL
    if ([NSProcessInfo.processInfo.arguments containsObject:@"--test-location"])
        fprintf(stderr, "Washol location-error=%ld\n", (long)error.code);
#endif
    if (self.finish) self.finish(nil);
}
- (void)locationManager:(CLLocationManager *)manager didUpdateLocations:(NSArray<CLLocation *> *)locations {
    CLLocation *point = locations.lastObject;
    manager.delegate = nil;
    if (!point || point.horizontalAccuracy < 0) { if (self.finish) self.finish(nil); return; }
    self.geocoder = [CLGeocoder new];
    [self.geocoder reverseGeocodeLocation:point completionHandler:^(NSArray<CLPlacemark *> *results, NSError *error){
        CLPlacemark *place = error ? nil : results.firstObject;
#ifdef WASHOL_LOCAL
        if ([NSProcessInfo.processInfo.arguments containsObject:@"--test-location"])
            fprintf(stderr, "Washol geocode-error=%ld\n", (long)error.code);
#endif
        NSString *name = place.locality ?: place.subAdministrativeArea ?: place.administrativeArea;
        NSString *district = [place.ISOcountryCode isEqualToString:@"ID"] ?
            (place.subAdministrativeArea ?: place.locality) : nil;
        if (self.finish) self.finish(place.timeZone && name ? @{
            @"name":name, @"lat":@(point.coordinate.latitude), @"lon":@(point.coordinate.longitude),
            @"municipality":district ?: @"",
            @"zone":place.timeZone.name, @"automatic":@YES
        } : nil);
    }];
}
@end

char *washol_locate(bool interactive, int *failure) {
    @autoreleasepool {
        dispatch_semaphore_t ready = dispatch_semaphore_create(0);
        __block NSDictionary *result = nil;
        __block int reason = 0;
        WasholLocator *locator = [WasholLocator new];
        dispatch_async(dispatch_get_main_queue(), ^{
            __weak WasholLocator *weakLocator = locator;
            locator.finish = ^(NSDictionary *value){
                WasholLocator *current = weakLocator;
                current.finish = nil;
                current.manager.delegate = nil;
                CLAuthorizationStatus status = current.manager.authorizationStatus;
                if (status == kCLAuthorizationStatusDenied || status == kCLAuthorizationStatusRestricted) reason = 1;
                if (status == kCLAuthorizationStatusNotDetermined) reason = 2;
                result = value;
                dispatch_semaphore_signal(ready);
            };
            locator.interactive = interactive;
            locator.manager = [CLLocationManager new];
            locator.manager.desiredAccuracy = kCLLocationAccuracyKilometer;
            locator.manager.delegate = locator;
        });
        long failed = dispatch_semaphore_wait(ready, dispatch_time(DISPATCH_TIME_NOW, 40*NSEC_PER_SEC));
        dispatch_async(dispatch_get_main_queue(), ^{
            locator.finish = nil;
            locator.manager.delegate = nil;
            [locator.geocoder cancelGeocode];
        });
        if (failed || !result) {
            *failure = failed ? 0 : reason;
            return NULL;
        }
        NSData *data = [NSJSONSerialization dataWithJSONObject:result options:0 error:nil];
        NSString *json = [[NSString alloc] initWithData:data encoding:NSUTF8StringEncoding];
        return json ? strdup(json.UTF8String) : NULL;
    }
}

void washol_free(char *value) { free(value); }

@interface WasholPresenter : NSObject <UNUserNotificationCenterDelegate>
#ifdef WASHOL_LOCAL
@property(atomic,copy) NSString *presentedTest;
#endif
@end

@implementation WasholPresenter
- (void)userNotificationCenter:(UNUserNotificationCenter *)center
       willPresentNotification:(UNNotification *)notification
         withCompletionHandler:(void (^)(UNNotificationPresentationOptions))complete {
#ifdef WASHOL_LOCAL
    if ([notification.request.identifier hasPrefix:@"washol-test-"]) {
        self.presentedTest = notification.request.identifier;
    }
#endif
    complete(UNNotificationPresentationOptionBanner | UNNotificationPresentationOptionSound | UNNotificationPresentationOptionList);
}
@end

static WasholPresenter *presenter;

void washol_prepare_notifications(void) {
    if (!NSBundle.mainBundle.bundleIdentifier) return;
    presenter = [WasholPresenter new];
    UNUserNotificationCenter.currentNotificationCenter.delegate = presenter;
}

// Read-only diagnostic. Report counts without exposing prayer times or location.
void washol_notification_status(void) {
    @autoreleasepool {
        UNUserNotificationCenter *center = UNUserNotificationCenter.currentNotificationCenter;
        dispatch_semaphore_t ready = dispatch_semaphore_create(0);
        [center getNotificationSettingsWithCompletionHandler:^(UNNotificationSettings *settings) {
            [center getPendingNotificationRequestsWithCompletionHandler:^(NSArray<UNNotificationRequest *> *pending) {
                NSMutableSet *dates = [NSMutableSet set];
                for (UNNotificationRequest *request in pending) {
                    if ([request.trigger isKindOfClass:UNCalendarNotificationTrigger.class]) {
                        NSDate *date = [(UNCalendarNotificationTrigger *)request.trigger nextTriggerDate];
                        if (date) [dates addObject:date];
                    }
                }
                printf("authorized=%d pending=%lu uniqueDates=%lu\n",
                    settings.authorizationStatus == UNAuthorizationStatusAuthorized,
                    (unsigned long)pending.count, (unsigned long)dates.count);
                dispatch_semaphore_signal(ready);
            }];
        }];
        if (dispatch_semaphore_wait(ready,dispatch_time(DISPATCH_TIME_NOW,5*NSEC_PER_SEC))) {
            fprintf(stderr, "Washol notification status unavailable\n");
        }
    }
}

static int requestPermission(UNUserNotificationCenter *center) {
    dispatch_semaphore_t ready = dispatch_semaphore_create(0);
    __block int status = 2;
    [center requestAuthorizationWithOptions:UNAuthorizationOptionAlert|UNAuthorizationOptionSound
                         completionHandler:^(BOOL granted, NSError *error){
        status = error ? 2 : granted ? 0 : 1;
        dispatch_semaphore_signal(ready);
    }];
    if (dispatch_semaphore_wait(ready, dispatch_time(DISPATCH_TIME_NOW,60*NSEC_PER_SEC))) return 2;
    return status;
}

static UNNotificationRequest *requestAt(NSString *identifier, NSDate *date, NSString *title, NSString *body) {
    NSCalendar *calendar = [[NSCalendar alloc] initWithCalendarIdentifier:NSCalendarIdentifierGregorian];
    calendar.timeZone = [NSTimeZone timeZoneForSecondsFromGMT:0];
    NSDateComponents *parts = [calendar components:NSCalendarUnitYear|NSCalendarUnitMonth|NSCalendarUnitDay|NSCalendarUnitHour|NSCalendarUnitMinute|NSCalendarUnitSecond fromDate:date];
    parts.timeZone = calendar.timeZone;
    UNMutableNotificationContent *content = [UNMutableNotificationContent new];
    content.title = title;
    content.body = body;
    content.sound = UNNotificationSound.defaultSound;
    UNCalendarNotificationTrigger *trigger = [UNCalendarNotificationTrigger triggerWithDateMatchingComponents:parts repeats:NO];
    return [UNNotificationRequest requestWithIdentifier:identifier content:content trigger:trigger];
}

// The bundle owns a separate notification queue from the Swift edition.
int washol_notify(const char *json) {
    @autoreleasepool {
        if (!NSBundle.mainBundle.bundleIdentifier) return 3;
        UNUserNotificationCenter *center = UNUserNotificationCenter.currentNotificationCenter;
        if (!json) { [center removeAllPendingNotificationRequests]; return 0; }
        int status = requestPermission(center);
        if (status) return status;
        NSData *data = [NSData dataWithBytes:json length:strlen(json)];
        NSArray *list = [NSJSONSerialization JSONObjectWithData:data options:0 error:nil];
        if (!list.count) return 2;
        [center removeAllPendingNotificationRequests];
        dispatch_group_t group = dispatch_group_create();
        dispatch_semaphore_t errors = dispatch_semaphore_create(0);
        for (NSDictionary *item in list) {
            NSDate *date = [NSDate dateWithTimeIntervalSince1970:[item[@"at"] doubleValue]];
            if (date.timeIntervalSinceNow <= 0) continue;
            NSString *source = [item[@"official"] boolValue] ? @"Kementerian Agama Republik Indonesia" : @"Perkiraan";
            UNNotificationRequest *request = requestAt([item[@"at"] stringValue], date,
                [@"Pengingat " stringByAppendingString:item[@"name"]],
                [NSString stringWithFormat:@"%@ • %@ • %@",item[@"time"],item[@"name"],source]);
            dispatch_group_enter(group);
            [center addNotificationRequest:request withCompletionHandler:^(NSError *error){
                if (error) dispatch_semaphore_signal(errors);
                dispatch_group_leave(group);
            }];
        }
        if (dispatch_group_wait(group,dispatch_time(DISPATCH_TIME_NOW,10*NSEC_PER_SEC))) return 2;
        return dispatch_semaphore_wait(errors,DISPATCH_TIME_NOW) == 0 ? 2 : 0;
    }
}

// Preserve an unknown result when the system cannot answer in time.
int washol_alerts_denied(void) {
    if (!NSBundle.mainBundle.bundleIdentifier) return -1;
    dispatch_semaphore_t ready = dispatch_semaphore_create(0);
    __block BOOL denied = NO;
    [UNUserNotificationCenter.currentNotificationCenter getNotificationSettingsWithCompletionHandler:^(UNNotificationSettings *settings){
        denied = settings.authorizationStatus == UNAuthorizationStatusDenied;
        dispatch_semaphore_signal(ready);
    }];
    if (dispatch_semaphore_wait(ready, dispatch_time(DISPATCH_TIME_NOW, 3*NSEC_PER_SEC))) return -1;
    return denied ? 1 : 0;
}

#ifdef WASHOL_LOCAL
// One calendar request through the production path, isolated from prayer IDs.
void washol_test_notification(void) {
    @autoreleasepool {
        if (!NSBundle.mainBundle.bundleIdentifier) return;
        UNUserNotificationCenter *center = UNUserNotificationCenter.currentNotificationCenter;
        int status = requestPermission(center);
        if (status) {
            fprintf(stderr, "Washol notification=%s\n", status == 1 ? "denied" : "permission-unavailable");
            return;
        }
        NSString *identifier = [@"washol-test-" stringByAppendingString:NSUUID.UUID.UUIDString];
        NSDate *date = [NSDate dateWithTimeIntervalSinceNow:8];
        UNNotificationRequest *request = requestAt(identifier, date, @"Uji notifikasi Washol",
            @"Ini pengujian pengingat. Jadwal salat tetap sama.");
        dispatch_semaphore_t ready = dispatch_semaphore_create(0);
        __block BOOL accepted = NO;
        [center addNotificationRequest:request withCompletionHandler:^(NSError *error) {
            accepted = !error;
            dispatch_semaphore_signal(ready);
        }];
        if (dispatch_semaphore_wait(ready, dispatch_time(DISPATCH_TIME_NOW, 5*NSEC_PER_SEC)) || !accepted) {
            [center removePendingNotificationRequestsWithIdentifiers:@[identifier]];
            fprintf(stderr, "Washol notification=queue-failed\n");
            return;
        }
        fprintf(stderr, "Washol notification=accepted\n");
        [NSThread sleepForTimeInterval:11];
        __block BOOL delivered = NO;
        [center getDeliveredNotificationsWithCompletionHandler:^(NSArray<UNNotification *> *notifications) {
            for (UNNotification *n in notifications) {
                if ([identifier isEqualToString:n.request.identifier]) delivered = YES;
            }
            dispatch_semaphore_signal(ready);
        }];
        long timeout = dispatch_semaphore_wait(ready, dispatch_time(DISPATCH_TIME_NOW, 5*NSEC_PER_SEC));
        fprintf(stderr, "Washol foreground=%d in-center=%s\n",
                [identifier isEqualToString:presenter.presentedTest], timeout ? "unknown" : delivered ? "yes" : "no");
        [center removePendingNotificationRequestsWithIdentifiers:@[identifier]];
    }
}
#endif
