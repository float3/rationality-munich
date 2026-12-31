//! The page for the ACX weekend in February 2027, with its sign-up.
//!
//! The sign-up form is a Google Form. The page links to it rather than
//! embedding it: an embed is an iframe that loads Google's scripts and
//! cookies, and this site promises that pages load nothing from other
//! servers. The link is the same pattern as the mailing list's on
//! `/subscribe`.
//!
//! Until `FORM` is set the page says sign-up is not open yet, so it can be
//! merged and built before the form exists. It is not linked from any other
//! page or the sitemap yet.

use crate::demo::{ARROW, AT};

/// The Google Form's short link (`https://forms.gle/…`), once the form
/// exists.
pub const FORM: Option<&str> = None;

pub fn page() -> String {
    let signup = match FORM {
        Some(url) => format!(
            r##"<a class="button primary submit-button" href="{url}">Go to the sign-up form {ARROW}</a>
<p class="small-note">The form is run by Google, not by this site. Nothing is sent to Google until you open it; you don’t need a Google account. <a href="#privacy">What we store</a></p>"##
        ),
        None => r##"<p>Sign-up is not open yet. It will open on this page.</p>"##.to_string(),
    };
    format!(
        r##"<main id="main" class="wrap reading-page">
<div class="page-heading"><p class="eyebrow">WEEKEND · 26–28 FEBRUARY 2027</p><h1>The 4th Unofficial ACX Weekend</h1><p>Friday afternoon to Sunday evening, at a hotel in Unterföhring, next to the S-Bahn station just outside Munich.</p></div>
<article class="prose">
<p>A weekend for people who read ACX or LessWrong or are interested in rationality. It is unofficial: run by people from the community, not by Scott Alexander or ACX. The programme is an unconference: the people who come propose and run the sessions. People come from all over Germany and from neighbouring countries, so you don’t need to live in Munich.</p>
<h2>Rooms</h2><p>Please book your own room with the hotel and pay for it yourself; the organisers don’t book or pay for rooms. If you want to share a room, say so on the form and we can put you in touch with others who do.</p>
<h2>Sign up</h2>
{signup}
<h2 id="privacy">What the sign-up stores</h2>
<p>The form asks for your name, your email address, which days you come, any dietary needs, whether you want to share a room, and any comments. We use them only to plan this weekend: numbers, food, rooms, and emails about the weekend.</p>
<p>The legal basis is your consent (Art. 6(1)(a) GDPR), which you give by ticking the box on the form. Dietary needs can say something about your health or religion; you don’t have to give them, and if you do, you consent to us using them for the catering (Art. 9(2)(a) GDPR). You can withdraw your consent at any time by writing to the contact on the <a href="{AT}/privacy/">privacy page</a>, and we delete your entry.</p>
<p>Only the organisers see the answers. If you ask to share a room and tick that box, we pass your name and email address to the others looking for a roommate, and to nobody else.</p>
<p>The form and the answers are stored by Google (Google Ireland Limited), in the organisers’ Google account, and Google may process them outside the EU, including in the United States. Google’s own privacy policy applies to what it records when you open the form. We delete the form and every answer by 31 May 2027.</p>
<p>Who is responsible, and your rights to a copy, correction or deletion and to complain to a data protection authority, are on the <a href="{AT}/privacy/">privacy page</a>.</p>
</article>
</main>"##
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn without_a_form_the_page_says_sign_up_is_not_open() {
        if FORM.is_none() {
            assert!(page().contains("Sign-up is not open yet"));
            assert!(!page().contains("forms.gle"));
        }
    }
}
