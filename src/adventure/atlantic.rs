use super::{choose, delivered, dial, go, rig, wait, Card::*, Scene};

pub(super) fn cats(path: &[u8]) -> Scene {
    // Both orders work. The first passenger decides which house is occupied
    // first. Carry only one basket and put it down before picking up another.
    let black = go("Bookstall. A black cat in a book box");
    let grey = go("Tailor. A grey cat curled in a hat");
    let empty = wait(
        "Arcade. Two empty little houses",
        "Dry and warm. Fetch a passenger first.",
    );
    let full = wait(
        "Stop at the other shop",
        "There's a nose pressed against the basket lid. Take this passenger to the arcade first.",
    );
    match path {
        []=>choose("Beneath the awnings",
            "Selin. We're taking down our stalls for winter. I've built two little houses in the arcade. Would you give our shop cats a ride? One basket, I'm afraid.",
            "Two cats, one basket, unlimited patience. We can start at either shop.",
            vec![black,empty,grey]).start_at(1),
        [first]=>choose("Basket on the sidecar",
            if *first==0 {"Selin. The black one's climbed in with a whole dictionary. Take them both somewhere dry."}
            else {"Selin. The grey one's wearing the hat. Best take it along. Mind the brim."},
            "The arcade is halfway between the two stalls. We'll come back for the other cat.",
            vec![full, go("Arcade. Set down the basket"),full]).start_at(*first),
        [first,_]=>{
            let gone=wait("Empty stall. One warm square","That cat's indoors already. Check the other end.");
            choose("One house left",
                if *first==0 {"Selin. A black tail hangs out of the first window. The tailor's trying to pack up."}
                else {"Selin. A hat's just appeared in the first window. The bookseller's waiting for us."},
                "Pick up our other passenger. I can see a pair of ears from here.",
                vec![if *first==0 {gone}else{black},wait("Arcade. One cat in residence","An empty basket returns an echoing purr."),if *first==0 {grey}else{gone}]).start_at(1)
        }
        [_,_,second]=>choose("Home under the arch",
            "Selin. There's room in the second house. I'll put the Christmas ribbons over the doors.",
            "Back to the middle, Santa. The tenancy agreements can wait.",
            vec![full,go("Arcade. Let the second cat out"),full]).start_at(*second),
        [0,..]=>delivered(Dictionary),
        _=>delivered(Hat),
    }
}

pub(super) fn snow(path: &[u8]) -> Scene {
    match path {
        []=>choose("The paper shop",
            "Lotte. My brother's built a snowy scene in the market window. But he's got to stand behind it shaking the snow. He's never seen his own show.",
            "The bike has a spare drive belt. Find something with holes in it to sift paper flakes over the roofs.",
            vec![wait("A copper basin","Every flake stays in the basin."),go("A flour sieve"),wait("A wire coat hanger","All the snow falls in one lump.")]),
        [_]=>rig("On the centre stand",
            "Lotte. Let the back wheel drive the sieve. One shake per bar of waltz, please. The wheel turns once on each of the three beats.",
            "The sieve must go three times slower than the wheel. A long belt can reach the top of the window.",
            vec![dial("Belt",&["Short","Long"],1,"The belt ends halfway up the window. Try the longer one."),
                 dial("One shake every",&["One turn","Two turns","Three turns"],2,"Count one, two, three. A shake every beat or two buries the village.")]),
        [_,_]=>choose("A view from the pavement",
            "Lotte. He thinks there's a real snowstorm in there. Shall we open the roof over the rooftops or the dancers?",
            "The wheel will keep time without us. We've both earned a look.",
            vec![go("Open the chute over the chimneys"),go("Open the chute over the dancers")]),
        [_,_,0]=>delivered(Roofs),
        _=>delivered(Dancers),
    }
}

pub(super) fn shoes(path: &[u8]) -> Scene {
    match path {
        []=>choose("The long window",
            "Birna. We put shoes by the window for the Yule Lads. Grandad's never had a turn. Could you fetch his enormous boot from the pool?",
            "A row of hooks at the swimming pool. His locker key has two notches and a star.",
            vec![wait("Star. One notch","The key won't turn. There's a second tooth."),wait("Moon. Two notches","Right count. Wrong sky."),go("Star. Two notches")]),
        [_]=>choose("A boot in the pannier",
            "Birna. Fly up to the window above the bakery. My sister's shoes are there. Leave room between them for Grandad.",
            "The baker's sign is a loaf. Look directly above it, one flight up.",
            vec![wait("Upstairs. One mitten","That's over the wool shop."),go("Upstairs. Two little shoes"),wait("Upstairs. A sleeping dog","That's above the grocer."),
                 wait("Street. Wool","Find the loaf and go up."),wait("Street. A loaf","One storey up from here."),wait("Street. Apples","The baker's next door.")]).map(3).start_at(3),
        [_,_]=>rig("The windowsill",
            "Birna. The boot's four tiles wide. We have six tiles of sill. Give each little shoe a tile right at the end.",
            "One tile on the far left, one on the far right. I'll hold the boot on a runner while you slide them apart.",
            vec![dial("Left shoe",&["Tile two","Tile one","Tile three"],1,"We need the first tile free of everything but the left shoe."),
                 dial("Right shoe",&["Tile five","Tile four","Tile six"],2,"One shoe's still in the way. Slide it to the last tile.")]),
        [_,_,_]=>choose("A little extra",
            "Birna. I'll put something from me right down in the toe. He'll only find it when he puts the boot on.",
            "Something soft, if I may. I once had to walk home on a walnut.",
            vec![go("Tuck in a pair of warm socks"),go("Roll up a drawing of all three shoes")]),
        [_,_,_,0]=>delivered(Socks),
        _=>delivered(Sketch),
    }
}

pub(super) fn lift(path: &[u8]) -> Scene {
    let street = wait(
        "Street. The bike stand",
        "Take the bike up the outside of the building. There's a face at each landing.",
    );
    let roof = go("Roof. A party under a water tower");
    let piano = go("Sixth. A pianist with a folding keyboard");
    let soup = go("Third. A cook with a soup urn");
    match path {
        []=>choose("Manhattan. Rooftop express",
            "Eddie. The lift's taking the night off. Two people still need a ride to our Christmas party. Can you take their luggage first?",
            "Panniers for luggage. A seat for one person. I'd start by finding our two fares above street level.",
            vec![wait("Roof. Water tower","Our passengers are farther down."),piano,soup,street]).map(1).start_at(3),
        [first]=>{
            let taken=wait("Luggage already aboard","One pannier free. There's a second parcel on another floor.");
            choose("The second pannier",if *first==1 {
                "Pianist. That's the keyboard stowed. Save the other side for the cook's urn. It's three floors down."
            }else{
                "Cook. The lid's tight. Get the keyboard three floors up, will you? I'll wait here."
            },"Stop at both floors, then bring the luggage and one passenger to the roof.",
            vec![wait("Roof. Water tower","One more load before we go up."),if *first==1{taken}else{piano},if *first==2{taken}else{soup},street]).map(1).start_at(*first)
        }
        [_,second]=>choose("Going up",
            if *second==1 {"Pianist. Room for me? I can play while everyone waits for supper."}
            else {"Cook. Can I ride up with you? I can start pouring while you fetch the music."},
            "Both panniers full, passenger seated. Make for the water tower.",
            vec![roof,wait("Sixth. Landing","Take the passenger to the roof."),wait("Third. Landing","The party is upstairs."),street]).map(1).start_at(*second),
        [first,_,_]=>choose("Last passenger",
            if *first==1 {"Eddie. Soup's up. Fetch the pianist on six before her bowl gets cold."}
            else {"Eddie. We have music. The cook's still waiting on three. I'll save him a seat."},
            "We left our first caller waiting. Go down to that landing and bring them straight up.",
            vec![wait("Roof. Party","Our last passenger is still below."),
                 if *first==1 {go("Sixth. Bring the pianist up")}else{wait("Sixth. Empty landing","The pianist's upstairs. The cook's three floors down.")},
                 if *first==2 {go("Third. Bring the cook up")}else{wait("Third. Empty landing","The cook's upstairs. The pianist's three floors up.")},street]).map(1),
        [1,..]=>delivered(Soup),
        _=>delivered(Piano),
    }
}

// A real path through six posts. Follow the edges of one of two
// continuous figures. Previously traced edges stay illuminated on the ice.
pub(crate) fn trace(star: bool) -> &'static [u8] {
    if star {
        &[4, 0, 2, 4]
    } else {
        &[4, 3, 0, 1, 2, 5, 4]
    }
}
pub(super) fn rink(path: &[u8]) -> Scene {
    const POSTS: [&str; 6] = [
        "Far left. Maple",
        "Far middle. Clock",
        "Far right. Lamp",
        "Near left. Bench",
        "Near middle. Gate",
        "Near right. Skate hire",
    ];
    let Some(&figure) = path.first() else {
        return choose("The park rink",
            "Luc. My sister's home with a cold. She can see the ice from her window. Can we draw her something with your silver runners?",
            "I'll light the trail behind the bike. Choose a figure. We'll start at the gate.",
            vec![go("A pennant pointing down to the gate"),go("A frame around the whole rink")]);
    };
    let route = trace(figure == 0);
    if path.len() == route.len() {
        return delivered(if figure == 0 { Pennant } else { Frame });
    }
    let from = route[path.len() - 1];
    let to = route[path.len()];
    let story=match (from,to){
        (4,0)=>"Luc. From the gate, go diagonally to the far left. The maple marks the first corner.",
        (0,2)=>"Luc. Cross all the way to the lamp. Keep to the far side.",
        (4,3)=>"Luc. Take the near side left, past the bench.",
        (3,0)=>"Luc. Now straight across to the maple on the far side.",
        (0,1)=>"Luc. Trace the far side. Stop by the clock in the middle.",
        (1,2)=>"Luc. Past the clock to the lamp on the right.",
        (2,5)=>"Luc. Come back along the right side to skate hire.",
        _=>"Luc. She's at the glass! Close the last gap at the gate in the middle of the near side.",
    };
    choose("A ribbon of light",story,"Choose the end of each line. I'll keep the light off until you confirm. We can redraw a line if you like.",
        POSTS.iter().enumerate().map(|(i,&p)|{
            if i==usize::from(to) {go(p)}
            else if i==usize::from(from){wait(p,"We're already here. Pick the next post.")}
            else {wait(p,"That would break the outline. The last line stays lit.")}
        }).collect()).map(3).start_at(from)
}
