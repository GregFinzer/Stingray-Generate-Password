# Main Page

Choose a word style and select **Generate Passwords**. The defaults produce 100 passwords, each 15–20 characters long. To make one password, change **Passwords to generate** to 1. To test an existing password, enter it under **Check a password** and select **Check**.

## Main Page Fields

### Dark mode

Optional. Turn on the dark palette or turn it off for the default light palette. [Compare themes](Themes.md).

![Red arrow pointing to Dark mode](Images/Dark-Mode.png)

### Word style

Required. Choose how the app builds the letters in each password.

- **Readable Nonsense** (default) combines consonants or consonant pairs with vowels and can add a final consonant. Each invented word has 3–16 letters. The app discards matches in its combined English and popular word lists. You can sound out the parts without relying on familiar words.
- **Popular Words** uses familiar words of 3–9 letters.
- **All Words** draws from both bundled lists.
- **Unreadable** shuffles individual letters and disables the Words fields.

In the three word styles, every word starts with one capital followed by lowercase letters. For exactly three words, allow three capitals. For example, two six-letter invented words, two digits and one symbol fill a 15-character password.

![Red arrow pointing to Word style](Images/Word-Style.png)

### Minimum Length

Required, 1–1,024 (up to four digits). Set the lower bound. Count all letters, digits and special characters together.

![Red arrow pointing to Minimum Length](Images/Minimum-Length.png)

### Maximum Length

Required, 1–1,024 (up to four digits). Set the upper bound at or above the minimum. Count all letters, digits and special characters together.

![Red arrow pointing to Maximum Length](Images/Maximum-Length.png)

### Minimum Numbers

Required, 0–1,024 (up to four digits). Set the lower bound. Count digits from 0 to 9. Set both values to 0 to exclude digits.

![Red arrow pointing to Minimum Numbers](Images/Minimum-Numbers.png)

### Maximum Numbers

Required, 0–1,024 (up to four digits). Set the upper bound at or above the minimum. Count digits from 0 to 9. Set both values to 0 to exclude digits.

![Red arrow pointing to Maximum Numbers](Images/Maximum-Numbers.png)

### Minimum Special Characters

Required, 0–1,024 (up to four digits). Set the lower bound. Count symbols from **Valid special characters**. Set both values to 0 to exclude them.

![Red arrow pointing to Minimum Special Characters](Images/Minimum-Special-Characters.png)

### Maximum Special Characters

Required, 0–1,024 (up to four digits). Set the upper bound at or above the minimum. Count symbols from **Valid special characters**. Set both values to 0 to exclude them.

![Red arrow pointing to Maximum Special Characters](Images/Maximum-Special-Characters.png)

### Minimum Uppercase Letters

Required, 0–1,024 (up to four digits). Set the lower bound. Count capitals A–Z. In word styles this count must equal the number of words.

![Red arrow pointing to Minimum Uppercase Letters](Images/Minimum-Uppercase-Letters.png)

### Maximum Uppercase Letters

Required, 0–1,024 (up to four digits). Set the upper bound at or above the minimum. Count capitals A–Z. In word styles this count must equal the number of words.

![Red arrow pointing to Maximum Uppercase Letters](Images/Maximum-Uppercase-Letters.png)

### Minimum Lowercase Letters

Required, 0–1,024 (up to four digits). Set the lower bound. Count letters a–z after allowing room for capitals, digits and symbols.

![Red arrow pointing to Minimum Lowercase Letters](Images/Minimum-Lowercase-Letters.png)

### Maximum Lowercase Letters

Required, 0–1,024 (up to four digits). Set the upper bound at or above the minimum. Count letters a–z after allowing room for capitals, digits and symbols.

![Red arrow pointing to Maximum Lowercase Letters](Images/Maximum-Lowercase-Letters.png)

### Minimum Words

Required for word styles, 1–1,024 (up to four digits). Set the lower bound. Count capitalized words per password. Unreadable disables both fields.

![Red arrow pointing to Minimum Words](Images/Minimum-Words.png)

### Maximum Words

Required for word styles, 1–1,024 (up to four digits). Set the upper bound at or above the minimum. Count capitalized words per password. Unreadable disables both fields.

![Red arrow pointing to Maximum Words](Images/Maximum-Words.png)

### Number position

Required. **Left** puts digits before the letters, **Right** after them and **Center** at the middle word boundary (halfway through a single word). **Random** chooses among the ends and word boundaries. Unreadable allows gaps between letters.

![Red arrow pointing to Number position](Images/Number-Position.png)

### Special character position

Required. Choose **Left**, **Right**, **Center** or **Random** independently of the digits. The same placement rules apply.

![Red arrow pointing to Special character position](Images/Special-Character-Position.png)

### Valid special characters

Required when the minimum special character count exceeds zero. Enter up to 256 punctuation marks or symbols, each fitting in one UTF-16 code unit. Spaces, letters and digits are invalid. An empty list excludes symbols.

![Red arrow pointing to Valid special characters](Images/Valid-Special-Characters.png)

### Passwords to generate

Required. Enter 1–10,000 (up to five digits). This sets the batch size.

![Red arrow pointing to Passwords to generate](Images/Passwords-To-Generate.png)

### Check a password

Required only for **Check**. Enter up to 1,024 UTF-16 code units. The field masks your entry and rejects blank input when checked.

![Red arrow pointing to Check a password](Images/Check-A-Password.png)

## Main Page Actions

### File

Open the [File menu](File-Menu.md) to exit.

![Red arrow pointing to File](Images/File.png)

### Help

Open the [Help menu](Help-Menu.md) for version information, documentation and logs.

![Red arrow pointing to Help](Images/Help.png)

### Reset settings

Restore the default generation rules and batch size. The theme and displayed results stay unchanged.

![Red arrow pointing to Reset settings](Images/Reset-Settings.png)

### Generate Passwords

Replace the results with a new batch, one password per line. If the requirements conflict, adjust the highlighted fields or ranges and try again.

![Red arrow pointing to Generate Passwords](Images/Generate-Passwords.png)

### Copy all

Copy the entire batch to the system clipboard. This button becomes available after generation.

![Red arrow pointing to Copy all](Images/Copy-All.png)

### Clear

Remove the results, test password and validation messages. Settings and clipboard contents remain unchanged.

![Red arrow pointing to Clear](Images/Clear.png)

### Check

Test the entry against the current rules, including word style and placement. Read the match confirmation or the reason for failure below the form. This checks rule compliance only.

![Red arrow pointing to Check](Images/Check.png)
