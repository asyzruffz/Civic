"""Profession routes. Each row describes an actual object or willing counterpart.
Locations are floor + local XZ, street XZ or the key of a character scene.
The last field is the item that leaves the station in the player's custody.
"""

# A formal kitchen order opens a second Courier route.
DISPATCH = [
    ((4,-3,6.65),"Take","Outgoing rack","Collect a sealed library lunch from the pass.","The lunch is in your custody.","meal"),
    ((11,-3,6.65),"Fit","Library locker","Align the meal tag with the collection slot and insert the tray.","The locker accepts the meal. The reading group gets a pickup notice.",""),
]

JOBS = [
    ("Restock the welcome kit", "Pack a returned loan satchel", [
        ((1,-7.4,-3.8),"Take","Loan cart","Pick up the returned satchel.","The loan cart is empty.","satchel"),
        ((1,-.6,6.7),"Route","Sorting mat","Slide the missing mic into the kit slot.","The mic is packed.","mic-kit"),
        ("student","Hand","Student","Give the kit to the waiting student.","The student tests the mic and signs the loan.","")]),
    ("Echo a theatre rehearsal", "Play the arcade encore", [
        ((3,7,6.7),"Take","Instrument case","Unpack the rehearsal keyboard.","The keyboard is ready.","keyboard"),
        ("musician","Play","House musician","Answer the house player's opening motif.","The musician echoes your phrase.","keyboard"),
        ((-31,-26,.8),"Play","Stage piano","Play the crowd's new refrain on stage.","The crowd joins the final chord.","")]),
    ("Prepare the reading group lunch", "Fill the library order", [
        ((4,-3.2,-4),"Take","Pantry","Take the tray with the library tag.","You have the tagged ingredients.","produce"),
        ((4,-2.4,-.3),"Balance","Kitchen scales","Portion the tray to match the order weight.","The portion matches the order.","tray"),
        ((4,3,6.7),"Fit","Tray sealer","Line up the seal and lock the lunch tray.","The library lunch is sealed.","meal"),
        ("cook","Hand","Pass cook","Hand the sealed lunch to the dispatch cook.","The cook accepts the tagged lunch.","")]),
    ("Arrange a visitor pickup", "Connect a visitor to the clinic", [
        ((12,10.4,6.6),"Take","Field radio","Collect a radio from the response bay.","Your channel is open.","radio"),
        ("snowdrop","Meet","Visitor in white","Ask the visitor where they want to go.","The visitor asks for Birch Clinic.","radio"),
        ((12,3.6,1.1),"Fit","Response channel","Match the visitor symbol to the clinic channel.","The clinic receives the request.","ticket"),
        ("paramedic","Hand","Response crew","Give the pickup ticket to the crew.","The crew accepts the visitor's pickup.","")]),
    ("Restore the library printer", "Repair an intake kiosk", [
        ((11,-2.4,-3.4),"Take","Test printer","Run a test and pull the striped slip.","The slip shows a gap in the pattern.","slip"),
        ((11,9.4,4.5),"Route","Circuit tester","Trace the missing track around the fault.","A replacement module slides out.","module"),
        ((11,3,6.6),"Fit","Library kiosk","Rotate the loan module into the socket.","The kiosk prints a clean ticket.","ticket"),
        ("technician","Hand","Kiosk technician","Show the clean ticket to the technician.","The intake queue can use the kiosk again.","")]),
    ("Process a visitor record", "Route a walk-in request", [
        ((5,-10.4,2.2),"Take","Intake tray","Take the next numbered request.","Your request is stamped for records.","slip"),
        ((5,7.6,-6.3),"Route","Record drawers","Guide the request to the matching file.","The file and request are paired.","folder"),
        ("clerk","Hand","Records clerk","Pass the matched file to the clerk.","The visitor receives a counter number.","")]),
    ("Deliver a library parcel", "Run the Eastbank delivery", [
        ((7,10.4,-.4),"Take","Outbound shelf","Pick up the parcel marked for Eastbank.","The dispatch flag drops.","parcel"),
        ((7,3,6.6),"Fit","Dispatch sleeve","Align the label with the dispatch sleeve.","The parcel is tagged for Eastbank.","tagged-parcel"),
        ("book-club","Hand","Reading group","Cross the canal and deliver the tagged parcel.","The reading group opens the parcel.","")]),
    ("Stand in for a missing actor", "Perform the prop exchange", [
        ((3,3.6,1.2),"Take","Script stand","Pick up the spare script in the green room.","Your entrance is marked.","script"),
        ("actor","Play","Scene partner","Mirror the partner's blocking cues.","Your partner passes you the crown.","crown"),
        ((3,-11,-4.15),"Fit","Prop wardrobe","Set the crown back on its marked stand.","The wardrobe is ready for the next cast.","")]),
    ("Open a vendor pitch", "Lay out an arcade stall", [
        ((2,3.6,-10.8),"Take","Booking desk","Collect the vendor footprint mat.","The reserved pitch is marked.","mat"),
        ((2,-7.4,7.5),"Route","Pitch model","Move the counter through the free aisle.","The vendor has a clear approach.","post"),
        ((2,-3.6,.5),"Fit","Queue post","Set the guide post toward the open lane.","The stall opens to the first customer.","")]),
    ("Test a trail sign", "Guide visitors to Pinewater", [
        ((16,-9.4,1.2),"Take","Stencil rack","Take the trailhead stencil.","You have the pine stencil.","stencil"),
        ((16,-3.6,-1.3),"Fit","Sign press","Register the symbol and press the sign.","The trail sign is ready.","sign"),
        ((114,3),"Fit","Trail fork","Turn the new sign toward the lodge and fit it.","The sign points to the lodge.",""),
        ("pine-trail","Meet","Trail visitor","Check the route with the hiker.","The hiker recognizes Pinewater Lodge.","")]),
    ("Verify a changed venue", "Print a correction", [
        ((6,-8.1,-3.7),"Take","Reporter desk","Collect the recorder for a venue check.","The recorder is running.","recorder"),
        ("night-owl","Meet","Evening witness","Record the witness's account with permission.","The witness saw the change of hall.","tape"),
        ((6,-1.8,-3.7),"Route","Source archive","Pair the recording with the signed schedule.","Both sources confirm Canalside Hall.","proof"),
        ((6,-8.4,2.2),"Fit","Bulletin press","Align the correction and print the bulletin.","The corrected issue goes on display.","")]),
    ("Reopen the drill lane", "Review the crowd route", [
        ((14,6.5,-6.6),"Take","Drill kit","Take the steward's inspection marker.","You have the drill marker.","post"),
        ((-96,37),"Route","Drill layout","Trace a clear path around the queue.","You have identified the pinch point.","post"),
        ((-85,32),"Fit","Lane divider","Turn the marked divider to clear the aisle.","The steward opens the drill lane.",""),
        ("firefighter","Meet","Drill steward","Check the rehearsal with the steward.","The next group passes without stopping.","")]),
    ("Review a storybook case", "Complete a fictional consultation", [
        ((12,-7,2.5),"Take","Case folio","Collect the next illustrated case.","The case contains a moon tile.","folder"),
        ((12,-10.4,-3.5),"Route","Pattern viewer","Slide the clue to its outline on the case model.","The matching illustration appears.","proof"),
        ("doctor","Hand","Clinic mentor","Give the fictional case summary to your mentor.","Your mentor records the next scene.","")]),
    ("Balance the show simulator", "Schedule a fictional stage load", [
        ((15,1.6,-6.8),"Take","Load tokens","Take a fictional lighting token.","You have the evening load.","module"),
        ((15,9.2,-3.3),"Balance","Grid simulator","Move the load to the requested level.","The simulated load fits the slot.","module"),
        ((15,9.4,-6.8),"Fit","Show controller","Fit the token into the evening window.","The model stage lights turn on.","")]),
    ("Connect a stranded shipment", "Dispatch the canal run", [
        ((7,-10.4,-6.9),"Take","Freight manifest","Take the stranded shipment's bay tag.","The canal crew is waiting.","ticket"),
        ((7,-2.4,-6.9),"Route","Depot map","Move the load to the free bay.","A departure plate is released.","sign"),
        ((17,-1.6,-6.8),"Fit","Departure board","Mount the plate at Old Canal Depot.","The departure board shows the canal run.",""),
        ("quay","Meet","Quay driver","Signal the driver to collect the load.","The driver confirms collection.","")]),
    ("Trace a duplicate receipt", "Balance the vendor ledger", [
        ((8,3.6,-6.9),"Take","Receipt tray","Pick up the unmatched till slip.","The goods number is legible.","slip"),
        ((8,6.5,6.6),"Pair","Ledger rail","Separate the overlapping slips and clear the missing sale.","Both sales now balance.","folder"),
        ("accountant","Balance","Accountant","Adjust the balance against the confirmed total.","The vendor and accountant agree on the total.","")]),
    ("Book a library visit", "Connect an outreach appointment", [
        ((13,-1.8,-4.4),"Take","Outreach calendar","Collect an accessible appointment card.","The reading group has an opening.","ticket"),
        ("social-worker","Meet","Outreach adviser","Check the visitor's preferred time.","The visitor prefers the afternoon stop.","ticket"),
        ((13,4.5,-6),"Route","Access map","Trace a route around the blocked stop.","The access route is attached.","map"),
        ("sunday","Hand","Park visitor","Give the appointment map to the visitor.","The visitor accepts the library appointment.","")]),
    ("Host a call and response", "Lead the closing show", [
        ((3,7,2.5),"Take","Host stand","Pick up the host microphone.","The stage mic is live.","microphone"),
        ("entertainer","Play","House performer","Teach the performer a short call.","The performer picks up the call.","microphone"),
        ("lantern","Play","Front row","Lead the audience through its reply.","The crowd carries the last line.","")]),
    ("Cut a neighbourhood reel", "Screen the evening feature", [
        ((6,-8.4,-6.8),"Take","Footage rack","Take the cleared neighbourhood footage.","You have the original reel.","tape"),
        ((6,8.4,-3.2),"Play","Edit deck","Cut the reel on the recorded beats.","The two takes play as one.","film"),
        ((6,1.6,-2.4),"Fit","Projector","Line up the reel and thread the projector.","The feature plays for the contributor.",""),
        ("producer","Meet","Producer","Check that the contributor approves the cut.","The reel enters the programme.","")]),
    ("Trial a fruit stall", "Fill a pop-up order", [
        ((8,-4.5,-6.6),"Take","Sample crate","Collect a trial box of orchard fruit.","You have the fruit sample.","produce"),
        ("citrus","Meet","Market shopper","Ask the shopper how much fruit they need.","The shopper requests a small bundle.","produce"),
        ((2,-7.4,.5),"Balance","Trial scale","Weigh out the requested bundle.","The bundle is packed.","parcel"),
        ("peppermint","Hand","Pickup customer","Deliver the bundle to the pickup customer.","The customer takes the order.","")]),
    ("Resolve a crossing dispute", "Guide a group across the canal", [
        ((9,4.5,-6.6),"Take","Patrol desk","Collect the crossing report.","The report marks the footbridge.","folder"),
        ("boardwalk","Meet","Canal witness","Compare the report with the witness's route.","The witness points out the waiting lane.","sign"),
        ((-20,3),"Fit","Crossing sign","Fit the arrow toward the verified approach.","The footbridge approach is marked.",""),
        ("canal-run","Meet","Eastbank runner","Confirm the group reached Eastbank.","The last runner checks in.","")]),
    ("Test a public square layout", "Clear a cart bottleneck", [
        ((15,-8.1,-3.2),"Route","Square model","Move the test cart around the obstruction.","The model identifies a better fitting.","post"),
        ((10,-6.6,-3),"Fit","Hall fitting","Orient the new divider on the trial floor.","The trial path is open.",""),
        ((10,-1.6,1.1),"Route","Crowd test","Send a second cart through the revised lane.","The test cart reaches the delivery bay.","")]),
    ("Build a trail beacon", "Field-test a guide device", [
        ((16,9.4,-6.8),"Take","Parts bin","Pick up the sample beacon core.","You have a loan module.","module"),
        ((16,3.6,-1.3),"Fit","Prototype rig","Turn the lens to the marked socket.","The prototype lights up.","beacon"),
        ((18,-7.4,-3.8),"Balance","Lodge test rig","Tune the light to the requested level.","The lodge accepts the light setting.","beacon"),
        ((159.4,-63,7),"Fit","Lookout mount","Install the beacon on the ridge lookout.","The lookout beacon is lit.","")]),
    ("Broker a shared booking", "Chair the hall forum", [
        ((5,-6,-6.6),"Take","Room board","Collect both requests for the same hall.","Two groups need the same room.","folder"),
        ("politician","Meet","Council chair","Check which booking can move.","The choir can switch time slots.","folder"),
        ((5,-3.9,-3.5),"Route","Booking model","Slide the choir into the open time slot.","Both groups seal the agreement.","proof"),
        ((10,4.6,1.1),"Fit","Hall register","Align the seals and lodge the booking.","Canalside Hall displays the shared programme.","")]),
]
