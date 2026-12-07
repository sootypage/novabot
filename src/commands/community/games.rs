use std::{
    collections::{BTreeMap, BTreeSet},
    sync::LazyLock,
};

use tokio::sync::Mutex;

use super::*;

const GAME_SECONDS: i64 = 15 * 60;

static GAMES: LazyLock<Mutex<Games>> = LazyLock::new(|| Mutex::new(Games::default()));

#[derive(Default)]
struct Games {
    hangman: BTreeMap<ChannelId, (i64, Hangman)>,
    trivia: BTreeMap<ChannelId, (i64, Question)>,
    connect: BTreeMap<ChannelId, (i64, ConnectFour)>,
    rps: BTreeMap<String, (i64, Rps)>,
}

struct Hangman {
    answer: &'static str,
    guessed: BTreeSet<char>,
    misses: u8,
}

#[derive(Clone, Copy)]
struct Question {
    category: &'static str,
    text: &'static str,
    answers: &'static [&'static str],
}

const QUESTIONS: &[Question] = &[
    Question {
        category: "science",
        text: "What is the chemical symbol for gold?",
        answers: &["au"],
    },
    Question {
        category: "science",
        text: "What planet has the shortest year?",
        answers: &["mercury"],
    },
    Question {
        category: "science",
        text: "What gas makes up most of Earth's atmosphere?",
        answers: &["nitrogen"],
    },
    Question {
        category: "geography",
        text: "What is the capital of Australia?",
        answers: &["canberra"],
    },
    Question {
        category: "geography",
        text: "What is the largest ocean on Earth?",
        answers: &["pacific", "pacific ocean", "the pacific"],
    },
    Question {
        category: "geography",
        text: "Mount Fuji is in which country?",
        answers: &["japan"],
    },
    Question {
        category: "minecraft",
        text: "What dimension contains End Cities?",
        answers: &["the end", "end"],
    },
    Question {
        category: "minecraft",
        text: "Which block is used to build a standard Nether portal frame?",
        answers: &["obsidian"],
    },
    Question {
        category: "minecraft",
        text: "Which mob drops blaze rods?",
        answers: &["blaze", "blazes"],
    },
];

const WORDS: &[(&str, &[&str])] = &[
    (
        "animals",
        &[
            "wombat", "platypus", "echidna", "kangaroo", "dingo", "cockatoo",
        ],
    ),
    (
        "minecraft",
        &[
            "obsidian",
            "redstone",
            "enderman",
            "axolotl",
            "stronghold",
            "emerald",
        ],
    ),
    (
        "space",
        &[
            "mercury",
            "asteroid",
            "telescope",
            "nebula",
            "satellite",
            "constellation",
        ],
    ),
];

struct ConnectFour {
    players: [UserId; 2],
    board: [[u8; 7]; 6],
    accepted: bool,
    turn: usize,
}

impl ConnectFour {
    fn won(&self, row: usize, col: usize) -> bool {
        let token = self.board[row][col];
        [(1, 0), (0, 1), (1, 1), (1, -1)]
            .into_iter()
            .any(|(dr, dc)| {
                let count = |dr: isize, dc: isize| {
                    (1..=3)
                        .take_while(|distance| {
                            let r = row as isize + dr * distance;
                            let c = col as isize + dc * distance;
                            (0..6).contains(&r)
                                && (0..7).contains(&c)
                                && self.board[r as usize][c as usize] == token
                        })
                        .count()
                };
                1 + count(dr, dc) + count(-dr, -dc) >= 4
            })
    }

    fn render(&self) -> String {
        let board: Vec<String> = self
            .board
            .iter()
            .map(|row| {
                row.iter()
                    .map(|tile| match tile {
                        1 => "🔴",
                        2 => "🟡",
                        _ => "⚪",
                    })
                    .collect()
            })
            .collect();
        format!("1️⃣2️⃣3️⃣4️⃣5️⃣6️⃣7️⃣\n{}", board.join("\n"))
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Hand {
    Rock,
    Paper,
    Scissors,
}

impl Hand {
    fn name(self) -> &'static str {
        match self {
            Self::Rock => "rock",
            Self::Paper => "paper",
            Self::Scissors => "scissors",
        }
    }

    fn beats(self, other: Self) -> bool {
        matches!(
            (self, other),
            (Self::Rock, Self::Scissors)
                | (Self::Paper, Self::Rock)
                | (Self::Scissors, Self::Paper)
        )
    }
}

struct Rps {
    players: [UserId; 2],
    channel: ChannelId,
    plays: [Option<Hand>; 2],
}

pub(super) async fn execute(command: &Invocation<'_>, name: &str) -> Result<()> {
    if name == "joke" {
        const JOKES: &[&str] = &[
            "Why was the computer cold? It left its Windows open.",
            "Why did the scarecrow get promoted? It was outstanding in its field.",
            "Why did the cookie go to the doctor? It felt crummy.",
            "What do you call a bear with no teeth? A gummy bear.",
            "Why did the Minecraft player take a ladder to bed? They wanted to level up.",
            "Why do programmers prefer dark mode? Light attracts bugs.",
        ];
        return command.reply(JOKES[fastrand::usize(..JOKES.len())]).await;
    }

    let target = if matches!(name, "connect4" | "rps")
        && command
            .args
            .first()
            .is_some_and(|arg| arg.starts_with("<@") || arg.parse::<u64>().is_ok())
    {
        let target = command.user_arg(0)?;
        require(
            target != command.user(),
            "Choose another member to challenge.",
        )?;
        let member = command.guild_id()?.member(command.http(), target).await?;
        require(!member.user.bot, "Choose a human player.")?;
        Some(target)
    } else {
        None
    };

    let mut games = GAMES.lock().await;
    let timestamp = now();
    games.hangman.retain(|_, (until, _)| *until > timestamp);
    games.trivia.retain(|_, (until, _)| *until > timestamp);
    games.connect.retain(|_, (until, _)| *until > timestamp);
    games.rps.retain(|_, (until, _)| *until > timestamp);
    let end = timestamp + GAME_SECONDS;
    let channel = command.msg.channel_id;
    let result = match name {
        "hangman" => (channel, hangman(&mut games, channel, end, command.args)?),
        "trivia" => (channel, trivia(&mut games, channel, end, command.args)?),
        "connect4" => (channel, connect(&mut games, command, target, end)?),
        "rps" => rps(&mut games, command, target, end)?,
        _ => unreachable!(),
    };
    drop(games);
    if result.0 == channel {
        command.reply(result.1).await
    } else {
        result
            .0
            .send_message(command.http(), message(result.1))
            .await?;
        command
            .reply("Both moves are in. I posted the result in the original channel.")
            .await
    }
}

fn hangman(games: &mut Games, channel: ChannelId, end: i64, args: &[&str]) -> Result<String> {
    let first = args
        .first()
        .copied()
        .unwrap_or_default()
        .to_ascii_lowercase();
    if first == "guess" {
        let guess = args
            .get(1)
            .ok_or_else(|| problem("Usage: !hangman guess <letter>"))?
            .to_ascii_lowercase();
        let letter = guess
            .chars()
            .next()
            .filter(|letter| letter.is_ascii_lowercase() && guess.len() == 1)
            .ok_or_else(|| problem("Guess one letter at a time."))?;
        let (expires, game) = games
            .hangman
            .get_mut(&channel)
            .ok_or_else(|| problem("Start a round with !hangman [category]."))?;
        require(
            game.guessed.insert(letter),
            "That letter was already guessed.",
        )?;
        *expires = end;
        if !game.answer.contains(letter) {
            game.misses += 1;
        }
        let answer = game.answer;
        let won = answer.chars().all(|letter| game.guessed.contains(&letter));
        if won || game.misses == 6 {
            games.hangman.remove(&channel);
            return Ok(format!(
                "{} The word was **{answer}**.",
                if won { "You won!" } else { "Out of guesses." }
            ));
        }
        return Ok(hangman_board(game));
    }
    if let Some((_, game)) = games.hangman.get(&channel) {
        return Ok(hangman_board(game));
    }
    let groups: Vec<_> = WORDS
        .iter()
        .filter(|(category, _)| first.is_empty() || category == &first.as_str())
        .collect();
    require(
        !groups.is_empty(),
        "Hangman categories: animals, minecraft, space.",
    )?;
    let (category, words) = groups[fastrand::usize(..groups.len())];
    let game = Hangman {
        answer: words[fastrand::usize(..words.len())],
        guessed: BTreeSet::new(),
        misses: 0,
    };
    let description = format!("**Hangman · {category}**\n{}", hangman_board(&game));
    games.hangman.insert(channel, (end, game));
    Ok(description)
}

fn hangman_board(game: &Hangman) -> String {
    let letters: Vec<_> = game
        .answer
        .chars()
        .map(|letter| {
            if game.guessed.contains(&letter) {
                letter
            } else {
                '＿'
            }
        })
        .collect();
    let guessed: String = game.guessed.iter().collect();
    format!(
        "{} · {} wrong guesses left · Tried: {}\nUse !hangman guess <letter>.",
        letters
            .iter()
            .map(char::to_string)
            .collect::<Vec<_>>()
            .join(" "),
        6 - game.misses,
        if guessed.is_empty() { "none" } else { &guessed }
    )
}

fn trivia(games: &mut Games, channel: ChannelId, end: i64, args: &[&str]) -> Result<String> {
    if args.first() == Some(&"answer") {
        let answer = args[1..].join(" ").to_ascii_lowercase();
        require(!answer.is_empty(), "Usage: !trivia answer <answer>")?;
        let (_, question) = games
            .trivia
            .get(&channel)
            .ok_or_else(|| problem("Start a round with !trivia [category]."))?;
        if question.answers.contains(&answer.as_str()) {
            games.trivia.remove(&channel);
            return Ok("Correct! 🎉".into());
        }
        return Ok("That's incorrect. Try another answer.".into());
    }
    if let Some((_, question)) = games.trivia.get(&channel) {
        return Ok(format!(
            "**Trivia · {}**\n{}\nUse !trivia answer <answer>.",
            question.category, question.text
        ));
    }
    let category = args
        .first()
        .copied()
        .unwrap_or_default()
        .to_ascii_lowercase();
    let questions: Vec<_> = QUESTIONS
        .iter()
        .filter(|question| category.is_empty() || question.category == category)
        .collect();
    require(
        !questions.is_empty(),
        "Trivia categories: science, geography, minecraft.",
    )?;
    let question = *questions[fastrand::usize(..questions.len())];
    games.trivia.insert(channel, (end, question));
    Ok(format!(
        "**Trivia · {}**\n{}\nUse !trivia answer <answer>.",
        question.category, question.text
    ))
}

fn connect(
    games: &mut Games,
    command: &Invocation<'_>,
    target: Option<UserId>,
    end: i64,
) -> Result<String> {
    let channel = command.msg.channel_id;
    if let Some(target) = target {
        require(
            !games.connect.contains_key(&channel),
            "This channel already has a Connect Four challenge or game.",
        )?;
        games.connect.insert(
            channel,
            (
                end,
                ConnectFour {
                    players: [command.user(), target],
                    board: [[0; 7]; 6],
                    accepted: false,
                    turn: 0,
                },
            ),
        );
        return Ok(format!(
            "<@{}> challenged <@{target}>. The challenged player can use !connect4 accept.",
            command.user()
        ));
    }
    let (expires, game) = games
        .connect
        .get_mut(&channel)
        .ok_or_else(|| problem("Usage: !connect4 @user"))?;
    match command.args.first().copied() {
        Some("accept") => {
            require(
                !game.accepted && game.players[1] == command.user(),
                "Only the challenged player can accept a pending game.",
            )?;
            game.accepted = true;
            *expires = end;
        }
        Some("quit") => {
            require(
                game.players.contains(&command.user()),
                "Only the players can end this game.",
            )?;
            games.connect.remove(&channel);
            return Ok("Connect Four game ended.".into());
        }
        Some("drop") => {
            require(
                game.accepted && game.players[game.turn] == command.user(),
                "Wait for your turn in an accepted game.",
            )?;
            let col: usize = command.value(1, "Usage: !connect4 drop <1–7>")?;
            require((1..=7).contains(&col), "Choose a column from 1 to 7.")?;
            let col = col - 1;
            let row = (0..6)
                .rev()
                .find(|row| game.board[*row][col] == 0)
                .ok_or_else(|| problem("That column is full."))?;
            game.board[row][col] = (game.turn + 1) as u8;
            *expires = end;
            let won = game.won(row, col);
            let draw = game.board[0].iter().all(|tile| *tile != 0);
            if won || draw {
                let result = format!(
                    "{}\n{}",
                    game.render(),
                    if won {
                        format!("<@{}> wins!", command.user())
                    } else {
                        "Draw!".into()
                    }
                );
                games.connect.remove(&channel);
                return Ok(result);
            }
            game.turn = 1 - game.turn;
        }
        None if !game.accepted => {
            return Ok(format!(
                "Waiting for <@{}> to use !connect4 accept.",
                game.players[1]
            ))
        }
        None => {}
        _ => {
            return Err(problem(
                "Use !connect4 accept, !connect4 drop <1–7>, or !connect4 quit.",
            ))
        }
    }
    Ok(format!(
        "{}\n<@{}>'s turn · use !connect4 drop <1–7>.",
        game.render(),
        game.players[game.turn]
    ))
}

fn rps(
    games: &mut Games,
    command: &Invocation<'_>,
    target: Option<UserId>,
    end: i64,
) -> Result<(ChannelId, String)> {
    if let Some(target) = target {
        require(
            !games.rps.values().any(|(_, game)| {
                game.players.contains(&command.user()) && game.channel == command.msg.channel_id
            }),
            "You already have a pending match in this channel.",
        )?;
        let code = uuid::Uuid::new_v4().simple().to_string()[..8].to_owned();
        let channel = command.msg.channel_id;
        games.rps.insert(
            code.clone(),
            (
                end,
                Rps {
                    players: [command.user(), target],
                    channel,
                    plays: [None; 2],
                },
            ),
        );
        return Ok((channel, format!("<@{}> challenged <@{target}>. Both players should DM NovaBot: !rps play {code} <rock|paper|scissors>.", command.user())));
    }
    require(
        command.msg.guild_id.is_none(),
        "DM NovaBot your move so the other player can't see it.",
    )?;
    let ["play", code, hand] = command.args else {
        return Err(problem(
            "Usage: !rps play <match code> <rock|paper|scissors>",
        ));
    };
    let (_, game) = games
        .rps
        .get_mut(*code)
        .ok_or_else(|| problem("Match not found or expired."))?;
    let player = game
        .players
        .iter()
        .position(|user| *user == command.user())
        .ok_or_else(|| problem("You are not in this match."))?;
    require(
        game.plays[player].is_none(),
        "Your move is already locked in.",
    )?;
    game.plays[player] = Some(match *hand {
        "rock" => Hand::Rock,
        "paper" => Hand::Paper,
        "scissors" => Hand::Scissors,
        _ => return Err(problem("Choose rock, paper, or scissors.")),
    });
    let [Some(first), Some(second)] = game.plays else {
        return Ok((
            command.msg.channel_id,
            "Move locked in. Waiting for the other player.".into(),
        ));
    };
    let [a, b] = game.players;
    let winner = if first == second {
        "Draw!".into()
    } else if first.beats(second) {
        format!("<@{a}> wins!")
    } else {
        format!("<@{b}> wins!")
    };
    let channel = game.channel;
    games.rps.remove(*code);
    Ok((
        channel,
        format!(
            "<@{a}> played {}. <@{b}> played {}. {winner}",
            first.name(),
            second.name()
        ),
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn connect_four_requires_four_adjacent_tiles_and_handles_both_diagonals() {
        let mut game = ConnectFour {
            players: [UserId::new(1), UserId::new(2)],
            board: [[0; 7]; 6],
            accepted: true,
            turn: 0,
        };
        for column in 0..3 {
            game.board[5][column] = 1;
        }
        assert!(!game.won(5, 2));
        game.board[5][3] = 1;
        assert!(game.won(5, 0));
        for step in 0..4 {
            game.board[step][step] = 2;
            game.board[step][6 - step] = 2;
        }
        assert!(game.won(0, 0));
        assert!(game.won(3, 3));
        assert!(game.won(0, 6));
        game.board[1][5] = 1;
        assert!(!game.won(0, 6));
    }
}
