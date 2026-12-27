# True / False / Maybe

**Uma linguagem experimental para que agentes de IA comuniquem o que sabem, o que ainda está em dúvida e o que precisam descobrir para decidir.**

> Quando a resposta é `maybe`, vale a pena gastar energia para saber mais?

O projeto nasce de uma observação da natureza. Um organismo tem energia limitada e precisa escolher entre agir, esperar ou investigar. Inspirado pela neurociência, o True / False / Maybe explora como representar essa escolha na comunicação entre inteligências artificiais.

**Estágio atual** — Concepção da linguagem. A sintaxe e as regras de decisão estão em estudo. O exemplo abaixo é pseudocódigo.

## Uma pergunta, três respostas

Um agente de irrigação pergunta a um agente que monitora uma horta se o solo está seco. A última leitura indicava solo seco, mas choveu depois da medição.

| Resposta | O que o agente sabe | Decisão possível |
| --- | --- | --- |
| `true` | Uma leitura atual confirma que o solo está seco. | Iniciar a irrigação. |
| `false` | Uma leitura atual indica umidade suficiente. | Manter a irrigação desligada. |
| `maybe` | A chuva tornou a leitura anterior inconclusiva. | Avaliar se vale a pena medir de novo. |

Nesse cenário, `maybe` preserva a dúvida sem atribuir uma probabilidade arbitrária. O agente pode explicar a causa da incerteza e indicar qual observação ajudaria a resolvê-la.

## Como o núcleo poderia tratar a dúvida

Suponha que uma leitura do sensor custe duas unidades de energia. O agente de irrigação pode gastar até três unidades para tomar a decisão.

```text
energia = 3
custo_leitura = 2

resposta = monitor.perguntar("O solo está seco?")

if resposta == maybe and energia >= custo_leitura {
    energia = energia - custo_leitura
    resposta = monitor.medir_novamente()
}

match resposta {
    true  => irrigar()
    false => manter_irrigacao_desligada()
    maybe => adiar_decisao()
}
```

Depois de uma nova leitura, sobra uma unidade de energia. Se o sensor continuar inconclusivo, o agente adia a decisão. Com apenas uma unidade desde o início, ele também adiaria a decisão, mas sem acionar o sensor.

Os dois agentes podem concordar que a resposta é `maybe` e ainda assim fazer escolhas diferentes. Cada um decide quanto pode gastar para reduzir a incerteza.

## Questões em aberto

- Quando duas IAs discordam, que evidência permitiria rever a resposta?
- Como combinar `maybe` com `true` e `false` em expressões com `and`, `or` e `not`?
- Como comparar o custo de buscar mais informação com o risco de agir ou esperar?

## Uso e licenciamento

**© 2026 Gustavo das Neves Vargas. Todos os direitos reservados.**

O núcleo do True / False / Maybe é um projeto proprietário. O acesso ao repositório, por si só, não concede uma licença de uso do software. Salvo nas hipóteses permitidas pela legislação aplicável ou pelos termos da plataforma, executar, copiar, modificar, integrar, redistribuir ou comercializar o software exige autorização prévia e por escrito do titular.

Você pode solicitar autorização para pesquisa, avaliação técnica ou uso comercial. O titular avalia cada pedido e pode negociar prazo, escopo e preço em um contrato separado.

### Como solicitar autorização

Envie o pedido diretamente a **Gustavo das Neves Vargas**, mantenedor do projeto, pelo mesmo canal em que você recebeu o acesso ao repositório. Inclua seu nome ou organização, a finalidade, o prazo e se pretende integrar o núcleo a outro produto ou oferecê-lo como serviço. Aguarde a autorização por escrito antes de iniciar o uso solicitado.

### Contribuições

Propostas de arquitetura e sugestões são bem-vindas. Antes de enviar código, combine com o mantenedor, por escrito, os termos da contribuição, incluindo os direitos de modificação, licenciamento comercial e transferência a terceiros. Envie apenas material que você tenha autorização para compartilhar.
