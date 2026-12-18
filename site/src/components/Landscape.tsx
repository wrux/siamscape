// The dusk river landscape from the game's loading screen.
export function Landscape({ className }: { className?: string }) {
  return (
    <svg className={className} viewBox="0 0 1440 900" preserveAspectRatio="xMidYMid slice" aria-hidden="true" focusable="false">
        <defs>
          <linearGradient id="sky" x2="0" y2="1">
            <stop stopColor="#171d38"/><stop offset=".4" stopColor="#514065"/>
            <stop offset=".73" stopColor="#cb6760"/><stop offset="1" stopColor="#ffc067"/>
          </linearGradient>
          <linearGradient id="river" x2="0" y2="1">
            <stop stopColor="#ad5b62"/><stop offset=".4" stopColor="#3e334f"/>
            <stop offset=".77" stopColor="#1a1d34"/><stop offset="1" stopColor="#101424"/>
          </linearGradient>
          <radialGradient id="light"><stop stopColor="#fff2ad"/><stop offset=".25" stopColor="#ffae43" stopOpacity=".7"/><stop offset="1" stopColor="#e8551c" stopOpacity="0"/></radialGradient>
          <g id="spire">
            <path d="M-58 0v-18h9v-11h6q-1-35 24-53l3-14h6l4-31 6-86 6 86 4 31h6l3 14q25 18 24 53h6v11h9V0Z"/>
            <path d="M-18-82h36m-33-9h30m-24-11H9m-18-9H9m-17-9H8" stroke="currentColor" strokeWidth="5"/>
          </g>
          <g id="hall">
            <path d="M-80 0v-75H80V0ZM0-173q5 45 74 88l13-14-5 29H-82l-5-29 13 14q69-43 74-88"/>
            <path d="M-100-92q25-3 100-59 75 56 100 59l11-20-6 30H-105l-6-30Z"/>
            <path d="M-58-57v36m28-36v36m30-36v36m30-36v36m28-36v36" stroke="#f1914e" strokeWidth="9"/>
          </g>
          <g id="palm">
            <path d="M-7 0Q7-138-36-215-10-183 10 0Z"/>
            <path d="M-35-208q-76-5-93 59 43-47 93-59-50 23-43 93 4-16 12-28l1-10 2 7q9-35 28-62 50 19 55 81 9-66-55-81 76-20 117 24-16-25-42-37l-13 1 7-5q-44-10-69 17 17-63 82-69-69-6-82 69-12-60-98-44 66 0 98 44-77-51-121 2 71-22 121-2"/>
          </g>
          <g id="lantern">
            <circle r="45" fill="url(#light)"/><path d="M0 0v32" stroke="#d67534" strokeWidth="3"/>
            <path d="M-7-13q-13 14 0 27H7q13-13 0-27Z" fill="#ff9d40"/>
            <ellipse rx="9" ry="13" fill="#ffe68b"/><path d="M-8-13H8m-16 27H8" stroke="#622c2a" strokeWidth="4"/>
          </g>
          <g id="boat" fill="#211e31">
            <path d="M-106-36Q-66-5 81-22l21-22-17 34Q24 7-84-4Z"/>
            <path d="M-41-13l1-31q10-18 20-1l7 33m-19-50-23 12h46Z"/>
            <path d="M-64-8l48-34M40-12v-62h22" stroke="#211e31" strokeWidth="3" fill="none"/>
            <use href="#lantern" transform="translate(58 -57) scale(.65)"/>
          </g>
        </defs>
        <path fill="url(#sky)" d="M0 0h1440v612H0z"/>
        <circle cx="722" cy="552" r="213" fill="url(#light)"/><circle cx="722" cy="552" r="85" fill="#ffdb8c"/>
        <path fill="#904b5a" d="M0 536Q177 409 350 513T721 555Q849 524 952 537T1440 446V617H0Z"/>
        <g fill="#764052" color="#764052">
          <use href="#spire" transform="translate(623 579) scale(.49)"/><use href="#spire" transform="translate(846 570) scale(.67)"/>
          <use href="#hall" transform="translate(743 585) scale(.32)"/>
          <path d="M0 577q390-43 667-6t773-50v92H0Z"/>
        </g>
        <path fill="url(#river)" d="M0 600h1440v300H0z"/>
        <path stroke="#ffbf64" fill="none" strokeWidth="4" opacity=".66" d="M666 604h138m-132 8h89m-44 9h70m-117 6h67m-32 11h59m-90 10h51m11 0h40m-63 9h64m-96 12h40m12 8h24m-52 13h34"/>
        <g fill="#402940" color="#402940">
          <use href="#spire" transform="translate(508 599) scale(1.4)"/><use href="#spire" transform="translate(597 600) scale(.69)"/>
          <use href="#hall" transform="translate(371 600) scale(1.35)"/><use href="#hall" transform="translate(947 595) scale(.88)"/>
          <use href="#palm" transform="translate(1063 595) scale(.81)"/>
          <path d="M0 548l569 39 95 21-664 46zm1440-20-498 42-115 34 613 43z"/>
        </g>
        <g fill="#231e35">
          <use href="#palm" transform="translate(185 608) scale(1.85)"/><use href="#palm" transform="translate(288 611) scale(.94)"/>
          <use href="#palm" transform="translate(1215 602) scale(-1.87 1.87)"/><use href="#hall" transform="translate(1315 628) scale(1.62)"/>
          <path d="M0 528q348 76 545 98L0 744zm1440 42-462 57 462 76Z"/>
        </g>
        <use href="#boat" transform="translate(584 673) scale(.91)"/><use href="#boat" transform="translate(874 628) scale(-.49 .49)"/>
        <path fill="none" stroke="#2c1d30" strokeWidth="4" d="M0 238Q240 540 530 501M1440 150Q1271 414 950 466"/>
        <path stroke="#2c1d30" strokeWidth="3" d="M138 366v12m115 63v11m116 39v14M1041 443v10m125-72v22m110-89v20m99-91v4"/>
        <use href="#lantern" x="138" y="388"/><use href="#lantern" x="253" y="463"/><use href="#lantern" x="369" y="506"/>
        <use href="#lantern" x="1041" y="462"/><use href="#lantern" x="1166" y="415"/><use href="#lantern" x="1276" y="346"/><use href="#lantern" x="1375" y="251"/>
      </svg>
  )
}

export function Emblem({ className }: { className?: string }) {
  return (
    <svg className={className} viewBox="0 0 100 60" aria-hidden="true" fill="none" stroke="currentColor" strokeWidth="2">
      <path d="M50 55Q21 34 50 3Q79 34 50 55ZM50 55Q17 54 13 16L35 30M50 55Q83 54 87 16L65 30M24 40L3 35Q18 59 50 55Q82 59 97 35L76 40" />
      <path fill="currentColor" d="M50 45Q40 35 50 21Q60 35 50 45" />
    </svg>
  )
}
