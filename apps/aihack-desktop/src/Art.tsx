// Deterministic decoration only. The game RNG never enters the WebView.
const noise = (i: number) => Math.abs(Math.sin(i * 97.33 + 1) * 14281) % 1;
const range = (n: number) => Array.from({ length: n }, (_, i) => i);
function Pine({ x, y, size }: { x: number; y: number; size: number }) {
  return (
    <g transform={`translate(${x} ${y}) scale(${size})`}>
      <path d="M0 -26L-3 -18H-1L-6 -12H-3L-8 -5H-4L-10 0H10L4 -5H8L3 -12H6L1 -18H3Z" />
      <rect x="-1" y="-3" width="2" height="6" />
    </g>
  );
}
export function Ruins() {
  return (
    <svg
      aria-hidden="true"
      className="ruins"
      viewBox="0 0 600 440"
      preserveAspectRatio="xMidYMid slice"
      shapeRendering="crispEdges"
    >
      <defs>
        <linearGradient id="night" x2="0" y2="1">
          <stop stopColor="#080f1c" />
          <stop offset=".43" stopColor="#174257" />
          <stop offset=".65" stopColor="#55857e" />
          <stop offset="1" stopColor="#0b121b" />
        </linearGradient>
        <radialGradient id="halo">
          <stop stopColor="#a3fff2" stopOpacity=".46" />
          <stop offset="1" stopColor="#46babe" stopOpacity="0" />
        </radialGradient>
        <radialGradient id="fire">
          <stop stopColor="#ffd275" stopOpacity=".64" />
          <stop offset="1" stopColor="#f87f24" stopOpacity="0" />
        </radialGradient>
        <linearGradient id="fade">
          <stop stopColor="#080e17" />
          <stop offset=".31" stopColor="#080e17" stopOpacity=".94" />
          <stop offset=".64" stopColor="#080e17" stopOpacity="0" />
        </linearGradient>
        <linearGradient id="well" x2="0" y2="1">
          <stop stopColor="#07121d" />
          <stop offset="1" stopColor="#31a8ab" />
        </linearGradient>
      </defs>
      <path fill="url(#night)" d="M0 0H600V440H0Z" />
      <circle cx="425" cy="128" r="149" fill="url(#halo)" />
      {range(180).map((i) => (
        <rect
          key={i}
          x={~~(noise(i) * 600)}
          y={~~(noise(i + 500) * 230)}
          width={i % 11 ? 1 : 2}
          height="1"
          opacity={0.3 + noise(i * 3) * 0.65}
          fill="#c5faff"
        />
      ))}
      <circle
        cx="425"
        cy="128"
        r="68"
        stroke="#dafdf1"
        strokeWidth=".5"
        fill="none"
        opacity=".3"
      />
      <circle cx="425" cy="128" r="53" fill="#c0ede1" />
      {range(26).map((i) => (
        <rect
          key={i}
          x={343 + noise(i) * 100}
          y={85 + i * 4}
          width={noise(i * 4) * 122}
          height={i % 5 ? 1 : 4}
          fill="#427385"
          opacity=".23"
        />
      ))}
      {["#295265", "#193646", "#102633"].map((fill, n) => (
        <g fill={fill} key={fill}>
          <path
            d={
              "M0 340 " +
              range(150)
                .map(
                  (i) =>
                    `L${4 * i} ${Math.floor(190 + n * 32 + 34 * Math.sin(i * 0.23 + n) + noise(i + n) * 10)}`,
                )
                .join(" ") +
              " V372H0Z"
            }
          />
          {range(60).map((i) => (
            <Pine
              key={i}
              x={10 * i}
              y={206 + n * 32 + 34 * Math.sin(i * 0.575 + n)}
              size={noise(i + 4 + n) * 0.9 + 0.35}
            />
          ))}
        </g>
      ))}
      <path fill="#0a1521" d="M200 337L340 276H515L600 300V440H200Z" />
      {[1, -1].map((side) => (
        <g key={side} transform={`translate(425 0) scale(${side} 1)`}>
          <path
            fill="#102032"
            d="M34 279V154L44 154V140H51V120H55V99H60V120H64V143H71V156H78V193H90V172H96V147H100V172H107V210H126V279Z"
          />
          <path
            stroke="#67868a"
            fill="none"
            d="M34 209V154H44V140H51V120H55V99M90 201V172H96V147"
          />
          {range(8).map((i) => (
            <rect
              key={i}
              x={i % 2 ? 49 : 61}
              y={158 + Math.floor(i / 2) * 18}
              width="2"
              height="7"
              fill={i % 3 ? "#070f19" : "#ffcb65"}
            />
          ))}
          <path fill="#162d3a" d="M0 130L12 152H20V165H28V181H36V280H0Z" />
          <path fill="#070f1a" stroke="#537e80" d="M0 154L34 192V283H0" />
          {range(9).map((i) => (
            <g key={i} transform={`translate(32 ${190 + i * 10})`}>
              <rect
                width="11"
                height="9"
                fill={i % 3 ? "#273a46" : "#31444b"}
              />
              <rect width="2" height="9" fill="#537076" />
            </g>
          ))}
          <path d="M0 174L26 204V277H0Z" fill="url(#well)" />
          <path
            d="M0 174L26 204V277"
            fill="none"
            stroke="#d9b061"
            strokeWidth="2"
          />
          <path d="M51 199V245L57 237L63 245V199" fill="#83393a" />
          <path d="M55 208H60L57 218Z" fill="#e1ae5a" />
          <rect x="51" y="256" width="8" height="27" fill="#141a20" />
          <circle cx="55" cy="250" r="25" fill="url(#fire)" />
          <path
            fill="#eb8735"
            d="M52 257L49 250L54 251L56 239L59 249L61 253L58 257Z"
          />
          <rect x="54" y="251" width="3" height="6" fill="#ffea92" />
          <path d="M0 278H61L124 351H0Z" fill="#0d1923" />
          {range(21).map((i) => (
            <path
              key={i}
              fill={i % 2 ? "#293d43" : "#22333b"}
              d={`M0 ${278 + i * 3}h${36 + i * 2}v2H0Z`}
            />
          ))}
          <path
            fill="#060d15"
            d="M67 342L98 309L124 313L166 285L209 300V440H0V384Z"
          />
          {range(12).map((i) => (
            <Pine
              key={i}
              x={95 + i * 9}
              y={330 - i * 2}
              size={1.4 + noise(i + side * 12) * 3}
            />
          ))}
        </g>
      ))}
      <path
        fill="#0a121c"
        d="M0 392L335 338L413 331L446 333L506 376L600 365V440H0Z"
      />
      <path d="M409 332L447 332L514 410H342Z" fill="#233039" />
      {range(40).map((i) => (
        <rect
          key={i}
          x={381 + noise(i + 9) * 95}
          y={342 + noise(i + 4) * 62}
          width={noise(i + 2) * 18}
          height="2"
          fill="#101d26"
        />
      ))}
      <g transform="translate(425 301)">
        <path
          fill="#050e18"
          d="M-6 13V3L-2 0H4L7 5V13L12 17L8 32L3 39H-9L-11 20Z"
        />
        <path
          fill="#ab4933"
          d="M-7 12L6 14L-1 38L-13 35L-31 41L-19 29L-24 26Z"
        />
        <path fill="#e17e48" d="M-7 12L2 13L-13 20L-20 28L-23 26Z" />
        <path d="M-6 10V4L-2 0H4L7 5V11" stroke="#eecf88" fill="none" />
        <path stroke="#adc8ba" strokeWidth="2" d="M8 23L23 40" />
        <path stroke="#e7b665" strokeWidth="2" d="M6 29L15 21" />
      </g>
      {range(43).map((i) => (
        <rect
          key={i}
          x={295 + noise(i + 17) * 300}
          y={275 + noise(i) * 135}
          height="2"
          width="1"
          fill="#fbba5e"
          opacity={noise(i + 3)}
        />
      ))}
      <rect width="600" height="440" fill="url(#fade)" />
    </svg>
  );
}

export function Crest({ large = false }: { large?: boolean }) {
  const sprite = [
    ".....gg.....",
    "....gggg....",
    ".....gg.....",
    "...ssssh....",
    "..sshsshd...",
    ".dshhsshhd..",
    ".shhsssshhd.",
    ".sdkkkkkkhd.",
    ".sdddggddd..",
    "..sdkgkgsd..",
    "..sdkgkgsd..",
    "...ssggsd...",
    "..ggsdhdgg..",
    ".sggssssggs.",
    "sd.derredsds",
    "d...drgrd..d",
  ];
  const colors: Record<string, string> = {
    g: "#edbd64",
    s: "#8aafbb",
    h: "#dbe7df",
    d: "#536478",
    k: "#10151b",
    r: "#a93f35",
    e: "#dd7844",
  };
  return (
    <svg
      aria-hidden="true"
      className={large ? "portrait" : "crest"}
      viewBox="0 0 12 16"
      shapeRendering="crispEdges"
    >
      {sprite.flatMap((row, y) =>
        Array.from(row, (c, x) =>
          c === "." ? null : (
            <rect
              key={x + y * 20}
              width="1"
              height="1"
              x={x}
              y={y}
              fill={colors[c]}
            />
          ),
        ),
      )}
    </svg>
  );
}
