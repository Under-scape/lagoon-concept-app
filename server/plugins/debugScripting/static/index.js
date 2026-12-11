/** @type {import('../../type').Plugin} */
export const Plugin = {
    identifier: "debugScripting",
    onEnable() {
        console.log('DebugScripting Enable !');

        this.sendModal("Welcome", {compo: [{type: 'text', content: `# Heading level 1

## Heading level 2

### Heading level 3

#### Heading level 4

##### Heading level 5

###### Heading level 6

Lorem ipsum dolor sit amet, **consectetur adipiscing elit**, sed do eiusmod tempor incididunt ut labore et dolore magna aliqua. *Ut enim ad minim veniam*, quis nostrud exercitation ullamco laboris nisi ut aliquip ex ea commodo consequat. ***Bold and italic*** together, ~~strikethrough~~, <u>underlined text</u>, <mark>highlighted text</mark>, H<sub>2</sub>O and x<sup>2</sup>.

Duis aute irure dolor in reprehenderit in voluptate velit esse cillum dolore eu fugiat nulla pariatur.  
Forced line break (two trailing spaces).

---

## Lists

- Item one
- Item two
  - Sub-item A
  - Sub-item B
    - Sub-sub-item
- Item three

1. First
2. Second
   1. Sub-step
   2. Another sub-step
3. Third

- [x] Completed task
- [ ] Pending task

## Blockquote

> Lorem ipsum dolor sit amet, consectetur adipiscing elit.
>
> > Nested quote: sed do eiusmod tempor incididunt.

## Links and images

[Example link](https://example.com)

Autolink: https://example.com

![Example image](https://picsum.photos/400/200)

## Code

Some \`inline code\` in a sentence.

\`\`\`ts
export class Greeter {
  name = 'World';

  greet(name: string): string {
    return \`Hello \${name}\`;
  }
}
\`\`\`

\`\`\`html
<div class="example">Hello</div>
\`\`\`

\`\`\`bash
npm install example-package
\`\`\`

## Table

| Name      | Role        | Status   |
|-----------|:-----------:|---------:|
| Alice     | Developer   | Active   |
| Bob       | Designer    | Away     |
| Charlie   | Product     | Active   |

## Miscellaneous

Sed ut perspiciatis unde omnis iste natus error sit voluptatem accusantium doloremque laudantium, totam rem aperiam, eaque ipsa quae ab illo inventore veritatis et quasi architecto beatae vitae dicta sunt explicabo.

Nemo enim ipsam voluptatem quia voluptas sit aspernatur aut odit aut fugit, sed quia consequuntur magni dolores eos qui ratione voluptatem sequi nesciunt.

<details>
<summary>Click to expand</summary>

Hidden content: lorem ipsum dolor sit amet.

</details>`}]});
    },
    onPluginEvent(content) {
        console.log(`DebugScripting : ${JSON.stringify(content)}`);
    }
};
