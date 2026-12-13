import type {ReactNode} from 'react';
import Link from '@docusaurus/Link';
import Translate, {translate} from '@docusaurus/Translate';
import useBaseUrl from '@docusaurus/useBaseUrl';
import Layout from '@theme/Layout';
import Heading from '@theme/Heading';

import styles from './index.module.css';

type Feature = {title: string; body: string};

const features: Feature[] = [
  {
    title: translate({id: 'home.feature.0.title', message: 'Mixer com canais'}),
    body: translate({id: 'home.feature.0.body', message: 'Saídas virtuais Game, Chat, Media e Aux, com volume próprio, regras que mandam cada app para o seu canal e a roda ChatMix do headset funcionando como no Windows.'}),
  },
  {
    title: translate({id: 'home.feature.1.title', message: 'Equalizador paramétrico'}),
    body: translate({id: 'home.feature.1.body', message: '10 bandas por canal com curva ao vivo, presets (passos, voz, graves), importação do AutoEq e uma curva de correção para o Nova 7. Trocar de preset não interrompe o som.'}),
  },
  {
    title: translate({id: 'home.feature.2.title', message: 'Microfone limpo'}),
    body: translate({id: 'home.feature.2.body', message: 'Sintonia Mic: redução de ruído WebRTC, supressão do clique do teclado, filtro de graves, ganho e EQ próprio, com medidores ao vivo.'}),
  },
  {
    title: translate({id: 'home.feature.3.title', message: 'Surround 7.1 virtual'}),
    body: translate({id: 'home.feature.3.body', message: 'Jogos em 7.1 são posicionados em volta da sua cabeça com uma HRTF, para você saber se o passo veio da frente ou de trás.'}),
  },
  {
    title: translate({id: 'home.feature.4.title', message: 'Modo streamer'}),
    body: translate({id: 'home.feature.4.body', message: 'Uma segunda mixagem, Sintonia Stream, para o OBS: volumes separados dos seus, e o seu EQ e a roda não vazam para a live.'}),
  },
  {
    title: translate({id: 'home.feature.5.title', message: 'Headset e bateria'}),
    body: translate({id: 'home.feature.5.body', message: 'Sidetone, volume e LED do microfone, limitador, desligamento automático, EQ do próprio headset, ícone na bandeja e avisos de bateria.'}),
  },
];

const tags = [
  translate({id: 'home.tag.0', message: 'Arctis Nova 7'}),
  translate({id: 'home.tag.1', message: 'PipeWire'}),
  translate({id: 'home.tag.2', message: 'Rust + GTK 4'}),
  translate({id: 'home.tag.3', message: 'Software livre'}),
];

export default function Home(): ReactNode {
  return (
    <Layout
      title={translate({id: 'home.title', message: 'O app do Arctis Nova 7 no Linux'})}
      description={translate({
        id: 'home.description',
        message: 'Sintonia é um app livre para o headset SteelSeries Arctis Nova 7 no Linux: mixer com canais e ChatMix, equalizador paramétrico, microfone com redução de ruído, surround 7.1 virtual e modo streamer.',
      })}>
      <header className={styles.hero}>
        <div className="container">
          <Heading as="h1" className={styles.title}>
            Sintonia
          </Heading>
          <p className={styles.tagline}>
            <Translate id="home.tagline">O que o SteelSeries GG e o Sonar fazem no Windows, para o Arctis Nova 7 no Linux. Livre e de código aberto.</Translate>
          </p>
          <div className={styles.roles}>
            {tags.map((r) => (
              <span key={r} className={styles.role}>
                {r}
              </span>
            ))}
          </div>
          <div className={styles.buttons}>
            <Link className="button button--primary button--lg" to="/docs/intro">
              <Translate id="home.docs">Ler a documentação</Translate>
            </Link>
            <Link className="button button--secondary button--lg" to="/docs/instalacao">
              <Translate id="home.install">Instalar</Translate>
            </Link>
          </div>
        </div>
      </header>
      <main className="container">
        <section className={styles.features}>
          {features.map((f) => (
            <div key={f.title} className={styles.card}>
              <Heading as="h3">{f.title}</Heading>
              <p>{f.body}</p>
            </div>
          ))}
        </section>
        <section className={styles.shot}>
          <img
            src={useBaseUrl('/img/screenshots/mixer.png')}
            alt={translate({id: 'home.shot', message: 'A página Mixer do Sintonia'})}
            width={500}
          />
        </section>
      </main>
    </Layout>
  );
}
