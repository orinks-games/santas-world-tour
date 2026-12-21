//! Second letters refer only to the original delivery or to events that
//! actually happened on this trip. Each household has its own Christmas.
use super::{Guide, Stamp};
use crate::crossing::{Echo, Site, Tone};
use crate::{line, City, Ctx, Ride, Run};
use City::*;
use Stamp::*;

// On the flight out, the islanders can remember an earlier visit even
// when the city beyond them has never received a parcel.
impl Site {
    pub fn news(self, ctx: &Ctx<Ride>) -> Option<&'static str> {
        use Tone::*;
        let echo = ctx
            .game
            .book
            .album
            .echoes
            .iter()
            .rev()
            .find(|e| e.site() == self)?;
        Some(match echo {
            Echo::Sound(Knock)=>"The twins on Lord Howe have opened a cake stall. Two taps on the counter buy a slice.",
            Echo::Sound(Whistle)=>"Nell's father has started a whistling choir on Lord Howe. The youngest member has just lost a front tooth.",
            Echo::Sound(Horse)=>"Dilorom's paper horse has an orchard now. The children bring a new apple to every show.",
            Echo::Sound(Bird)=>"Dilorom keeps a seat by the open window for the lark. Last week it brought a friend.",
            Echo::Sound(Hearth)=>"Rói and his grandmother have collected a family recipe from every window on their street.",
            Echo::Sound(Harbour)=>"Rói's grandmother is teaching the children to paint boat names. They practise on orange peel.",
            Echo::Sound(Fiddle)=>"Fran has fitted a little extra microphone at the station for the lunch tin players.",
            Echo::Sound(Rails)=>"The station rhythm has caught on. Fran says the school band can play the whole timetable.",
            Echo::Song(_)=>"Kai's cousins have opened a tape library in Hilo. The homecoming recording is out on loan again.",
            Echo::Sound(MessBell | Parka) => "Mina has hung last year's dispatch by the radio. The field team calls it the Christmas address book.",
            Echo::Sound(Bell|Water)=>return None,
        })
    }
}

pub struct Story {
    pub title: &'static str,
    pub road: &'static str,
    pub letter: &'static str,
    pub pip: &'static str,
}

impl City {
    pub fn again(self) -> Story {
        match self {
            Nairobi => Story { title: "The shared table", road: "Amina is setting out a second table. The first has names scratched into every enamel mug.", letter: "Santa, our pictures of the courtyard have come back from the printer. Fit them into one folding card so my aunt can see the whole supper from her hospital bed. The kitchen has the steaming pot, the stairs have the blue rail, and the roof has the orange lamp. Amina.", pip: "Read the order on the letter before you start." },
CapeTown => Story { title: "The cableway gets a passenger", road: "Jules has put a bench in the carriage. A wooden gull sits there with its wings sticking out.", letter: "Santa, the gull is too wide to ride with its wings out. Fold the wings, strap it into the bench and signal Auntie before sending it over. Jules.", pip: "Read the order on the letter before you start." },
Rio => Story { title: "A copy for Seu Ivo", road: "Joana has a small speaker on the stairs and an envelope for her neighbour Ivo, who worked through the song.", letter: "Papai Noel, Seu Ivo wants to hear both sides of the lane. Thread his little player with Dona Celina's first line, Beto's answer and the applause from both balconies. Joana.", pip: "Read the order on the letter before you start." },
BuenosAires => Story { title: "Rosa's second shift", road: "The club roof is warm. A roll of blue ribbon and a tin of nametags sit by the evening rota.", letter: "Papá Noel, Rosa wants to thank the new caretakers. Lay the club photo flat, attach the ribbon through its corner, then put the card on the welcome table where both shifts pass. Marisol.", pip: "Read the order on the letter before you start." },
            Auckland=>Story{
                title:"Maia's travelling post",
                road:"The bell you hung is still on the gate. A little wooden mail cart comes down the path on three wheels. Grandpa is chasing the fourth.",
                letter:"Dear Santa, Grandpa writes to anyone who rings our bell. We made a cart for the post. The axle is round with one flat side. Fit that wheel and pick a carving for the front. Take it round the world! Maia.",
                pip:"A travelling post office. We shall have to find a smaller stamp.",
            },
            Wellington=>Story{
                title:"A seat for the conductor",
                road:"Tui's music is still pinned behind glass. There is an empty seat on the cable car and a woolly hat keeping it warm.",
                letter:"Our conductor has retired, Santa. We saved him a ride on three little recordings. Can you put a voice and an instrument together for him? Either one can lead. Tui.",
                pip:"The conductor's hat has had an excellent view all afternoon.",
            },
            Sydney=>Story{
                title:"Jack's lost property counter",
                road:"There's a queue for Jack's pavlova on the quay. Three people in the queue have brought presents for strangers.",
                letter:"Santa, Mum found three things on the ferry after our concert. The knitting circle, crew and choir each lost one. I've promised a slice of pavlova to everyone who gets theirs back. Jack.",
                pip:"Lost property, three parcels. Found property, a very sticky teaspoon.",
            },
            Tokyo=>Story{
                title:"Aki's library train",
                road:"The bakery train has a new siding. Alongside the strawberry cakes, little books stand upright between the cake boards.",
                letter:"Santa, my brother can read now. We've made a lending library for the bakery queue. Put the lamp next to the engine, then the books. Keep the cake at the back so nobody gets cream on page one. Aki.",
                pip:"One passenger has already missed his stop. Chapter six, apparently.",
            },
            Manila=>Story{
                title:"A parol for the cabin",
                road:"Luz's father is home again. Between them they've filled the lane with star lanterns. One has a little round window.",
                letter:"Santa, Dad's friend will spend Christmas at sea. Our parol has a paper window. Stack two sheets to show a star with a boat or a fish. Light only gets through a shape cut in both sheets. Luz.",
                pip:"I've put my hat over the lamp. Strictly in the interests of rehearsal.",
            },
            Istanbul=>Story{
                title:"The ferry in a biscuit tin",
                road:"At the Kadıköy landing, Eleni opens last year's biscuit tin. Inside, a tiny white ferry rocks on a strip of blue ribbon.",
                letter:"Santa, Auntie made all those biscuits for our crossing. This little ferry is for her. The paint is still wet on the door numbers. Find the flat where she stirs her tea in a glass. Eleni.",
                pip:"A crossing in a biscuit tin. The return fare appears to be two crumbs.",
            },
            Vienna=>Story{
                title:"Otto's parcel stamp",
                road:"The carousel is turning in Otto's window. His apprentice has fitted a printing press where the ticket booth used to be.",
                letter:"Nicholas, the horses have a new job. Each turn will print a stamp and tap out a greeting. Match both little drums to the postmark, then try the handle. Otto.",
                pip:"Otto has offered me a job in the post room. Payment in marzipan.",
            },
            London=>Story{
                title:"Bea's wordless Christmas",
                road:"Bea's paper crown is in a frame behind the counter. A pile of tiny comics has arrived for her brother's ward.",
                letter:"Santa, this year the joke has no words. In the first picture a nurse plants two acorns. In the last, branches stick out of her wellies. Will you draw the missing picture and choose an encore? Bea.",
                pip:"Bea wanted a model. My ankles are remarkably expressive.",
            },
            NewYork=>Story{
                title:"Sam's pocket theatre",
                road:"Under the tree made of lobby lights, the doorman is selling paper tickets for a show inside a shoebox.",
                letter:"Santa, we're giving our doorman the night off to be a puppeteer. The toy lift jumps up two floors or down one. Pick up the puppet on 2 and bring it to the stage on 3. Open the doors at both. Sam.",
                pip:"A full house. Four rows of buttons and a thimble in the royal box.",
            },
            Montreal=>Story{
                title:"Jo's miniature snowplough",
                road:"Outside the duplex the snowplough driver is on his knees. He has brought the children a tiny copy of his plough with a sled behind it.",
                letter:"Père Noël, our neighbour is staying for réveillon this time. His toy sled has two baskets. A little brass scale shows the weight of each present. Make both sides weigh five so the sled will run. Jo.",
                pip:"One of the parcels smells wonderfully of butter. I promise not to alter its weight.",
            },
            Reykjavik=>Story{
                title:"A book with two Christmases",
                road:"The bookshop is full of readers in stocking feet. Gran has written a sequel with a little paper door on the cover.",
                letter:"Santa, the first book you bound is full of bookmarks. Gran needs a last page for the new one. There's a story behind the door and another up the stair. Find either ending and she'll read it to us. Sól.",
                pip:"Gran says I may keep the book till breakfast. One page an hour, I think.",
            },
            Vancouver=>Story{
                title:"Nell's floating post office",
                road:"The young skipper still wears Nell's ribbon. She's running the Christmas post from a table on the wharf. Three boats have come to collect it.",
                letter:"Santa, we have a letter from Grandpa for Kai's show. Only one boat returns the taps printed on the envelope. Ask the crews and give it to the one with the matching reply. Nell.",
                pip:"I've counted three boats and four captains. One of them is a rather small terrier.",
            },
            Honolulu=>Story{
                title:"Kai's garden audience",
                road:"There's a new microphone under the palms. Kai's cousins have put a paper flower on every chair in their outdoor studio.",
                letter:"Santa, Grandpa sent a letter for Maia. When our cousins cheer you can't hear him. There are four marks on my mixer. Split them equally between the reader and the crowd, then choose a performance. Kai.",
                pip:"The youngest member of the audience has asked for a second dress rehearsal.",
            },
        }
    }
}

impl Stamp {
    pub fn scene(self) -> &'static str {
        match self {
Courtyard => "The steam, rail and lamp form one tall picture. Auntie sends back a photograph of her breakfast tray with the card propped against the toast.",
Carriage => "Auntie unfolds the wings as the carriage arrives. The gull now presides over the biscuit tin.",
Counterpoint => "Ivo plays the recording and answers the applause through his open door with a spoon against a glass.",
Ribbons => "Both shifts find their names written beneath the photo. Rosa tears the ribbon into short pieces so everyone can take one home.",
            Pony=>"Maia clips a pony to the cart. Its hooves clatter down the path. Grandpa posts a letter through the roof and slips a spare bell into your hand.",
            Fantail=>"Maia turns the fantail's tail into a letter rack. It whistles as Grandpa posts a letter through the roof. He slips you a spare bell.",
            Hum=>"Tui starts alone. Two stops later a ukulele comes in. At home the conductor takes his hat off to the whole choir.",
            Strum=>"A ukulele sets the cable car rocking. Tui hums over the last chord. The conductor sends back a recording of himself punching one last ticket.",
            Parcels=>"Mum blows her whistle. The choir sings from the rescued page. A deckhand suddenly finds himself wearing a half-finished scarf.",
            Train=>"At the first stop, Aki's brother climbs onto a stool and reads aloud. Nobody minds when the cake takes the long way round.",
            Sail=>"A little boat floats across the cabin ceiling. Luz's father adds a paper passenger with a suitcase exactly like his.",
            Fish=>"A fish swims under the star. From the ship comes a drawing of the same fish, this time towing the moon.",
            Door=>"Auntie rests her spoon across her glass. The ferry fits between the two ends. Eleni calls it the shortest crossing in Istanbul.",
            Roll(Guide::Pony)=>"Two hoof taps and a little kick. Otto prints a horseshoe on the letter. His apprentice puts a pencil behind the pony's ear.",
            Roll(Guide::Fantail)=>"One tap and a flutter of two. Otto prints a feather on the letter. His apprentice cuts a matching quill for Maia.",
            Roll(Guide::Bell)=>"Two taps on each drum. Otto prints a bell on the letter and lets his apprentice sign the first stamp.",
            Forest=>"Bea folds the comic into a forest. By the end of the shift every bedside table has a little oak growing out of a boot.",
            Ballet=>"Bea makes the trees dance on the fold. Her brother tries the steps in his socks. A patient asks for a ticket to the next performance.",
            Puppet=>"A little curtain opens on the third floor. The puppet bows so low that the doorman has to lend it his hat all over again.",
            Tin=>"The biscuit tin rides on the left beside a scarf. The plough stops at Jo's chair and everyone helps themselves.",
            Globe=>"A wooden duck and a snow globe ride together on the left. The driver winds the plough again. The duck has asked for another go.",
            Kitchen=>"A floury page unrolls from the tin. Gran reads until the little baker opens a shop in the spine of the book.",
            Attic=>"A paper sea unrolls across the floor. Gran reads until the boat comes home and folds itself into a bookmark.",
            Ship(Guide::Pony)=>"Maple's crew stamp their boots in reply. Nell ties the letter to the young skipper's ribbon. Kai calls to say he can see the postmark.",
            Ship(Guide::Fantail)=>"Cedar's crew tap back and whistle. Nell slips a little feather into the envelope for Kai's cousins.",
            Ship(Guide::Bell)=>"Fir's crew tap twice and twice again. Nell rings the ship's bell as the young skipper puts the letter on the air for Kai.",
            Breakfast=>"Kai records a reading for two. You can hear a teaspoon between sentences. Grandpa has written, Dear Maia, will you teach me to make the next one?",
            Chorus=>"Kai's cousins take a line each. The whole garden gets the last one. Dear Maia, will you teach me to make the next one? Love, Grandpa.",
        }
    }

    pub fn card(self) -> &'static str {
        match self {
Courtyard => "Three folding panels climb from a kettle to an orange roof lamp.",
Carriage => "A gull with jointed wings rides downhill in a wooden carriage.",
Counterpoint => "A paper envelope holds three strips of music and a drawing of a glass.",
Ribbons => "A club photograph with a wide blue ribbon, signed in two different inks.",
            Pony=>"A wooden pony pulls a mail cart along the garden path. A child's pencil drawing is tucked behind its ear.",
            Fantail=>"A wooden fantail fans out its tail. The feathers hold letters from three streets.",
            Hum=>"A woolly hat rides the cable car. Tui's humming begins the conductor's record.",
            Strum=>"Four ukulele strings run up the hill to a punched ticket.",
            Parcels=>"Three slices of pavlova on the quay. A knitted scarf stretches from Jack to the ferry.",
            Train=>"A reading lamp shines on the smallest lending library in the bakery.",
            Sail=>"A boat with a paper passenger crosses the parol's circle of light.",
            Fish=>"A bright fish tows a paper moon over a cabin bunk.",
            Door=>"A toy ferry on a spoon above a glass of tea in Kadıköy.",
            Roll(Guide::Pony)=>"Otto's first sheet of horseshoe stamps. The apprentice signed every one.",
            Roll(Guide::Fantail)=>"A row of feather stamps and a quill waiting for Maia.",
            Roll(Guide::Bell)=>"Two pairs of dots and the outline of a bell. Otto has framed his apprentice's first print.",
            Forest=>"A little forest grows on the windowsill of the ward.",
            Ballet=>"Two oak trees in dancing boots take their final bow.",
            Puppet=>"A puppet in an enormous hat peeps out between velvet curtains.",
            Tin=>"A tin and scarf on the left of a tiny sled. There are crumbs in the driver's lap.",
            Globe=>"A duck in a flurry of snow rides past the réveillon table.",
            Kitchen=>"A tiny bakery opens between the pages of Gran's new book.",
            Attic=>"A paper boat sails across the fold of a blue map.",
            Ship(Guide::Pony)=>"A ribbon tied round a horseshoe envelope aboard Maple.",
            Ship(Guide::Fantail)=>"Cedar at the wharf. A feather peeps out of a letter.",
            Ship(Guide::Bell)=>"An envelope stamped with a bell hangs from Fir's rail.",
            Breakfast=>"Two chairs by a blue gate and a recording for a quiet breakfast.",
            Chorus=>"A street full of singers and a microphone draped in flowers.",
        }
    }
}

impl Run {
    pub fn letter(&self, ctx: &Ctx<Ride>, city: City) -> String {
        if !self.round.follow_up(city) {
            return ctx.tr(city.place().letter);
        }
        let mut text = vec![ctx.tr(city.again().letter)];
        let extra = match city {
            Auckland => match self.round.last(Honolulu) {
                Some(Breakfast) => {
                    "Grandpa still plays that breakfast recording while he cuts the toast."
                }
                Some(Chorus) => "The street choir from Kai's show meets here every Sunday now.",
                _ => match self.round.last(Auckland) {
                    Some(Pony) => "Our first pony delivers the morning paper now.",
                    Some(Fantail) => "Our first fantail is sorting the neighbours' post.",
                    _ => "",
                },
            },
            Sydney => match self.round.stamp(Wellington) {
                Some(Hum) => "Mum heard Tui humming on the radio. The choir wants to join in.",
                Some(Strum) => {
                    "Mum's been playing along with that cable car ukulele on two spoons."
                }
                _ => "",
            },
            London
                if self.round.stamp(Auckland).is_some() && self.round.stamp(Vienna).is_none() =>
            {
                "Otto sent his stamp in the post. I'll fit it to the cart while you draw."
            }
            Reykjavik => match self
                .echoes
                .iter()
                .find(|e| e.site() == crate::crossing::Site::Windows)
                .copied()
            {
                Some(crate::crossing::Echo::Sound(crate::crossing::Tone::Hearth)) => {
                    "Rói sent us a spoon for the kitchen story."
                }
                Some(_) => "Rói sent us a little boat for the attic story.",
                None => "",
            },
            Vancouver if self.round.stamp(Vienna).is_some() => {
                "Otto's apprentice printed the taps in Vienna."
            }
            Vancouver
                if self.round.stamp(Auckland).is_some() && self.round.stamp(London).is_some() =>
            {
                "Bea fitted Otto's stamp in London."
            }
            Vancouver => "Otto sent the pattern by radio. I copied it onto the envelope.",
            Honolulu if self.round.stamp(Vancouver).is_none() => {
                "Nell sent a copy straight to the studio."
            }
            _ => "",
        };
        if !extra.is_empty() {
            text.push(ctx.tr(extra));
        }
        if matches!(city, Vienna | Vancouver) {
            text.push(line(
                ctx,
                "Postmark. {signal}.",
                &[("signal", ctx.tr(self.round.guide().signal()))],
            ));
        }
        text.join(" ")
    }

    pub fn last_page(&self) -> &'static str {
        match (self.ending,self.round.stamp(Auckland)) {
            (Some(crate::progress::Ending::Maker),Some(_)) =>
                "Otto calls to offer Maia another carving lesson. This time she has a question for him. How do you make a wheel that stays on? Grandpa takes notes.",
            (Some(ending),_) => ending.story(),
            _=>"",
        }
    }

    pub fn home_post(&self) -> &'static str {
        match self.round.stamp(Honolulu) {
            Some(Breakfast)=>"Maia pulls up two chairs for the breakfast reading. By the second cup Grandpa is already sanding a wheel.",
            Some(Chorus)=>"The neighbours sing Grandpa's question through the gate. Maia hands him her apron. His first lesson starts now.",
            _ if self.round.stamp(Auckland).is_some()=>"Maia finds Grandpa's letter in the cart. Dear Maia, will you teach me? She hands him her smallest brush.",
            _=>"",
        }
    }
}
