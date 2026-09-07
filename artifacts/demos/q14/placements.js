// Comparison-only presentation over the runnable B02 viewer. Selection is unchanged.
(() => {
  const toolbar = document.querySelector('.toolbar');
  const canvas = document.querySelector('.canvas');
  const canvasHead = document.querySelector('.canvas-head');
  const summary = document.getElementById('dependency-summary');
  const label = document.getElementById('dependency-label');
  const back = document.getElementById('exit-dependencies');
  const navigation = document.createElement('div');
  navigation.id = 'dependency-navigation';
  toolbar.prepend(navigation);
  const choices = document.createElement('fieldset');
  choices.id = 'placement-choices';
  choices.innerHTML = `<legend>Compare the placement</legend>
    <div class="actions">
      <button type="button" data-placement="navigation" aria-pressed="true">A · Beside breadcrumbs (recommended)</button>
      <button type="button" data-placement="canvas" aria-pressed="false">B · Diagram header</button>
      <button type="button" data-placement="current" aria-pressed="false">Current placement</button>
    </div>
    <p id="placement-description" aria-live="polite"></p>
    <button type="button" id="restore-example">Restore dependency example</button>`;
  document.querySelector('#prototype-review .review-content').append(choices);
  let placement = 'navigation';
  const descriptions = {
    navigation: 'A places the return action before the breadcrumbs, with the dependency mode beside it. This treats returning as navigation. The row wraps above the breadcrumbs on a narrow screen.',
    canvas: 'B places the return action and dependency mode at the top of the diagram, before counts and zoom. This keeps the action attached to the view it closes.',
    current: 'The current control follows a long explanation below counts and zoom. Its wording and placement are shown unchanged for comparison.'
  };
  function place() {
    document.body.dataset.placement = placement;
    back.textContent = placement === 'current' ? 'Exit dependencies' : '← Back to previous view';
    back.title = 'Restore the starting scope and expansion; keep current filters';
    if (placement === 'navigation') {
      navigation.append(summary);
      summary.prepend(back);
    } else {
      canvas.insertBefore(summary, placement === 'canvas' ? canvasHead : document.getElementById('graph'));
      if (placement === 'canvas') summary.prepend(back);
      else summary.append(back);
    }
    navigation.hidden = !state.dependencies || placement !== 'navigation';
    if (state.dependencies && placement !== 'current') {
      label.textContent = `Direct dependencies of ${name(state.dependencies.selected)}`;
    }
  }
  const viewerRender = render;
  render = function (...args) {
    viewerRender(...args);
    place();
  };
  function choose(next) {
    placement = next;
    choices.querySelectorAll('[data-placement]').forEach(button => {
      button.setAttribute('aria-pressed', String(button.dataset.placement === next));
    });
    document.getElementById('placement-description').textContent = descriptions[next];
    // Render restores the original mode sentence for the baseline placement.
    render();
    fit();
  }
  function restoreExample() {
    state = initialState();
    selection = null;
    document.getElementById('filters').value = state.patterns.join('\n');
    document.getElementById('search').value = '';
    state.dependencies = OverarcherModel.captureDependencies(model, state, 'dep_demo:lib:dep_demo::search');
    state.expanded.clear();
    render('Placement comparison: search and its direct dependencies.');
    fit();
  }
  choices.querySelectorAll('[data-placement]').forEach(button => {
    button.onclick = () => choose(button.dataset.placement);
  });
  document.getElementById('restore-example').onclick = restoreExample;
  choose(placement);
  restoreExample();
})();
