"""Local characters in their workplaces and along the routes through the city."""

import json
from scenes import Scene, bounds, catalog, slug, scenes

# Site, role, position relative to the floor entrance scene, and greeting.
STAFF = [
    (1,"Student",-6,0,"Mara helped me start my portfolio. Look for her outside Learning House."),
    (2,"Event Planner",5.5,-9.5,"We keep a lane open between the vendor counters for deliveries."),
    (3,"Musician",-7,-2.5,"You can hear the afternoon rehearsal all the way across the canal."),
    (3,"Actor",5.5,-4,"I practice my lines here before we take the show out to the arcade."),
    (3,"Entertainer",-8.5,4,"Some nights we play to a packed house. Today you get the front row."),
    (4,"Cook",0,-5,"The stall orders come in here. Pickups go out through the front."),
    (5,"Politician",-7.75,-4.75,"The next open meeting is about the footbridge. Which route do you take?"),
    (5,"Clerk",2.25,3.25,"I keep a copy of every council decision in the archives."),
    (6,"Journalist",-6.5,-3.5,"The best leads come from waiting at Exchange Station and listening."),
    (6,"Producer",5,-5,"Quiet for a moment, please. We are recording the local news."),
    (7,"Dispatcher",-9.5,-3.5,"I can see the northern bridge from the control room."),
    (7,"Courier",8,-5,"Parcels for Eastbank go over the road bridge. I take the footbridge home."),
    (8,"Entrepreneur",-6,0,"My first shop was just a table under a parasol."),
    (8,"Accountant",6.5,-5.5,"The vendors bring their books here after the last stall closes."),
    (9,"Police Officer",3,-4,"The central bridge is the quietest crossing on foot."),
    (11,"Technician",0,-5,"I keep the library terminals running. Noor looks after the visitor kiosks."),
    (12,"Doctor",-8.5,-4,"The waiting room is just outside. Let me know if you need a seat."),
    (12,"Paramedic",8.25,2.5,"The crew keeps this bay clear so we can get moving quickly."),
    (13,"Social Worker",-4.5,-5,"We have a family lounge here and a second meeting space at Canalside Hall."),
    (14,"Firefighter",5,-4,"We run a drill here before taking the engine out."),
    (15,"Engineer",-7.25,-4.75,"The little bridge has to carry everyone leaving the playhouse at once."),
    (15,"Electrician",5.5,-5,"We test the new streetlights on this bench before they go up."),
    (16,"Designer",-6.5,-5.5,"Try looking at a pattern from the other side of the room. The colours change."),
    (16,"Inventor",6.5,-5.5,"The first prototype takes a week. Finding the right switch takes a month."),
]

WALKERS = [
    ("boardwalk", -16, 11), ("pine-trail", 119, -2), ("peppermint", -96, -14),
    ("book-club", 32, -14), ("raincoat", -58, -44), ("skater", 40, 13),
    ("night-owl", -99, -66), ("orchard", 76, 32), ("terraces", 80, 54),
    ("canal-run", 16, 9), ("sunday", 31, 38), ("vinyl", -114, -9),
    ("day-trip", 155, 33), ("quay", -42, 19), ("snowdrop", 75, -15),
    ("citrus", -44, -3), ("lantern", -25, -15),
]


# Residents who give directions between shifts.
DIRECTIONS = {
    "raincoat": ("Commuter", "Exchange Station keeps Eastbank parcels on the outbound shelf. The bridge is quicker than waiting for a lift."),
    "skater": ("Skater", "The reading group meets just north of the footbridge. I take the south bank when they crowd the path."),
    "orchard": ("Fruit grower", "I sent the fruit to Enterprise House for a stall trial. They weigh the samples at the arcade."),
    "terraces": ("Neighbour", "I book reading visits at Outreach House. The adviser marks an accessible route on the map."),
    "vinyl": ("Record collector", "I heard the piano on the arcade stage. The house musician rehearses inside Lantern Playhouse first."),
    "day-trip": ("Rambler", "Test the light at Pinewater Lodge before heading to the lookout. The mount is beside the ridge path."),
}


def person(key, label=None, line=None):
    visual = "characters."+key
    assert visual in catalog
    actor = Scene(visual)
    components = {}
    if line:
        components["SceneDialogue"] = f'(range: 2.2, speaker: Some("{label}"), messages: [{json.dumps(line)}])'
    actor.add("resident", VisualKey=f'("{visual}")',
              SolidBox=bounds([0,.905,0],[.76,1.81,.7]), **components)
    return actor.key


def populate(root, floors):
    for site, role, x, z, line in STAFF:
        actor = person("profession."+slug(role), role, line)
        # Jobs reuse this same person when they assign a work interaction.
        if role != "Student":
            scenes[actor].items["resident"]["InteractionPoint"] = f'(range: 2.25, dialogue: "mentor.{slug(role)}")'
        floors[site-1].link(actor, [x,0,z], 180 if z == -2.5 else 0)
    crowd = Scene("districts.residents")
    root.link(crowd.key)
    for i, (name, x, z) in enumerate(WALKERS):
        crowd.link(person("resident."+name, *DIRECTIONS.get(name, ())), [x,0,z], i*70%360)
