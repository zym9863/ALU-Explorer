<script lang="ts">
  import { createEventDispatcher } from 'svelte'
  import type { ArithmeticRequest, NumberBase, OperationType } from '../../types/arithmetic'

  export let disabled = false

  const dispatch = createEventDispatcher<{
    calculate: ArithmeticRequest
    clear: void
  }>()

  // 表单数据
  let operand1 = '10'
  let operand2 = '5'
  let inputBase: NumberBase = 'Decimal'
  let operation: OperationType = 'Add'
  let outputBase: NumberBase = 'Decimal'

  // 进制选项
  const baseOptions: { value: NumberBase; label: string }[] = [
    { value: 'Binary', label: '二进制' },
    { value: 'Decimal', label: '十进制' },
    { value: 'Hexadecimal', label: '十六进制' },
  ]

  // 运算类型选项
  const operationOptions: { value: OperationType; label: string; symbol: string }[] = [
    { value: 'Add', label: '加法', symbol: '+' },
    { value: 'Subtract', label: '减法', symbol: '-' },
    { value: 'Multiply', label: '乘法', symbol: '×' },
    { value: 'Divide', label: '除法', symbol: '÷' },
  ]

  /**
   * 处理表单提交
   */
  function handleSubmit() {
    if (!operand1.trim() || !operand2.trim()) {
      alert('请输入有效的操作数')
      return
    }

    const request: ArithmeticRequest = {
      operand1: operand1.trim(),
      operand2: operand2.trim(),
      input_base: inputBase,
      operation,
      output_base: outputBase,
    }

    dispatch('calculate', request)
  }

  /**
   * 清除表单
   */
  function handleClear() {
    operand1 = ''
    operand2 = ''
    dispatch('clear')
  }

  /**
   * 获取进制输入提示
   */
  function getPlaceholder(base: NumberBase): string {
    switch (base) {
      case 'Binary':
        return '例如: 1010 或 0b1010'
      case 'Decimal':
        return '例如: 42'
      case 'Hexadecimal':
        return '例如: FF 或 0xFF'
      default:
        return ''
    }
  }

  /**
   * 验证输入格式
   */
  function validateInput(value: string, base: NumberBase): boolean {
    if (!value.trim()) return false
    
    const cleaned = value.trim().toLowerCase()
    
    switch (base) {
      case 'Binary':
        const binaryStr = cleaned.replace(/^0b/, '')
        return /^[01]+$/.test(binaryStr)
      case 'Decimal':
        return /^-?\d+$/.test(cleaned)
      case 'Hexadecimal':
        const hexStr = cleaned.replace(/^0x/, '')
        return /^[0-9a-f]+$/.test(hexStr)
      default:
        return false
    }
  }

  // 响应式验证
  $: operand1Valid = validateInput(operand1, inputBase)
  $: operand2Valid = validateInput(operand2, inputBase)
  $: formValid = operand1Valid && operand2Valid
</script>

<form on:submit|preventDefault={handleSubmit} class="arithmetic-form">
  <!-- 操作数输入 -->
  <div class="form-group">
    <label for="operand1">第一个操作数:</label>
    <input
      id="operand1"
      type="text"
      bind:value={operand1}
      placeholder={getPlaceholder(inputBase)}
      class="input"
      class:invalid={operand1 && !operand1Valid}
      {disabled}
    />
    {#if operand1 && !operand1Valid}
      <div class="validation-error">
        输入格式不正确，请检查{baseOptions.find(b => b.value === inputBase)?.label}格式
      </div>
    {/if}
  </div>

  <div class="form-group">
    <label for="operand2">第二个操作数:</label>
    <input
      id="operand2"
      type="text"
      bind:value={operand2}
      placeholder={getPlaceholder(inputBase)}
      class="input"
      class:invalid={operand2 && !operand2Valid}
      {disabled}
    />
    {#if operand2 && !operand2Valid}
      <div class="validation-error">
        输入格式不正确，请检查{baseOptions.find(b => b.value === inputBase)?.label}格式
      </div>
    {/if}
  </div>

  <!-- 进制选择 -->
  <div class="form-group">
    <label for="input-base">输入进制:</label>
    <select id="input-base" bind:value={inputBase} class="select" {disabled}>
      {#each baseOptions as option}
        <option value={option.value}>{option.label}</option>
      {/each}
    </select>
  </div>

  <!-- 运算类型选择 -->
  <div class="form-group">
    <label for="operation">运算类型:</label>
    <select id="operation" bind:value={operation} class="select" {disabled}>
      {#each operationOptions as option}
        <option value={option.value}>{option.label} ({option.symbol})</option>
      {/each}
    </select>
  </div>

  <!-- 输出进制选择 -->
  <div class="form-group">
    <label for="output-base">输出进制:</label>
    <select id="output-base" bind:value={outputBase} class="select" {disabled}>
      {#each baseOptions as option}
        <option value={option.value}>{option.label}</option>
      {/each}
    </select>
  </div>

  <!-- 按钮组 -->
  <div class="button-group">
    <button 
      type="submit" 
      class="btn btn-primary"
      disabled={disabled || !formValid}
    >
      {disabled ? '计算中...' : '开始计算'}
    </button>
    <button 
      type="button" 
      class="btn btn-secondary"
      on:click={handleClear}
      {disabled}
    >
      清除
    </button>
  </div>
</form>

<style>
  .arithmetic-form {
    display: flex;
    flex-direction: column;
    gap: var(--spacing-lg);
  }

  .form-group {
    display: flex;
    flex-direction: column;
    gap: var(--spacing-sm);
    position: relative;
  }

  .form-group label {
    font-weight: 600;
    color: var(--neutral-800);
    font-size: 0.875rem;
    display: flex;
    align-items: center;
    gap: var(--spacing-xs);
    transition: color var(--transition-fast);
  }

  .form-group label::before {
    content: '';
    width: 6px;
    height: 6px;
    border-radius: 50%;
    background: var(--primary-400);
    transition: all var(--transition-fast);
  }

  .form-group:focus-within label {
    color: var(--primary-600);
  }

  .form-group:focus-within label::before {
    background: var(--primary-600);
    transform: scale(1.2);
  }

  /* 输入框和选择器增强 */
  .input,
  .select {
    border: 2px solid var(--neutral-200);
    padding: var(--spacing-md) var(--spacing-lg);
    border-radius: var(--radius-lg);
    font-size: 0.875rem;
    font-weight: 500;
    background: white;
    transition: all var(--transition-medium);
    font-family: var(--font-sans);
    position: relative;
    box-shadow: var(--shadow-sm);
  }

  .input::placeholder {
    color: var(--neutral-400);
    font-weight: 400;
  }

  .input:focus,
  .select:focus {
    outline: none;
    border-color: var(--primary-500);
    box-shadow: 0 0 0 4px var(--primary-100), var(--shadow-md);
    transform: translateY(-1px);
  }

  .input:hover:not(:focus),
  .select:hover {
    border-color: var(--neutral-300);
    box-shadow: var(--shadow-md);
  }

  .input.invalid {
    border-color: var(--error-500);
    box-shadow: 0 0 0 4px var(--error-100), var(--shadow-md);
    animation: shake 0.3s ease-in-out;
  }

  @keyframes shake {
    0%, 100% { transform: translateX(0); }
    25% { transform: translateX(-4px); }
    75% { transform: translateX(4px); }
  }

  .select {
    cursor: pointer;
    appearance: none;
    background-image: url("data:image/svg+xml,%3csvg xmlns='http://www.w3.org/2000/svg' fill='none' viewBox='0 0 20 20'%3e%3cpath stroke='%236b7280' stroke-linecap='round' stroke-linejoin='round' stroke-width='1.5' d='m6 8 4 4 4-4'/%3e%3c/svg%3e");
    background-position: right 12px center;
    background-repeat: no-repeat;
    background-size: 16px;
    padding-right: 40px;
  }

  .select:focus {
    background-image: url("data:image/svg+xml,%3csvg xmlns='http://www.w3.org/2000/svg' fill='none' viewBox='0 0 20 20'%3e%3cpath stroke='%234f46e5' stroke-linecap='round' stroke-linejoin='round' stroke-width='1.5' d='m6 8 4 4 4-4'/%3e%3c/svg%3e");
  }

  /* 验证错误消息增强 */
  .validation-error {
    color: var(--error-500);
    font-size: 0.8rem;
    font-weight: 500;
    margin-top: var(--spacing-xs);
    display: flex;
    align-items: center;
    gap: var(--spacing-xs);
    animation: slideInDown 0.3s ease-out;
  }

  .validation-error::before {
    content: '⚠️';
    font-size: 0.9rem;
  }

  @keyframes slideInDown {
    from {
      opacity: 0;
      transform: translateY(-8px);
    }
    to {
      opacity: 1;
      transform: translateY(0);
    }
  }

  /* 按钮组增强 */
  .button-group {
    display: flex;
    gap: var(--spacing-md);
    margin-top: var(--spacing-lg);
    padding-top: var(--spacing-lg);
    border-top: 1px solid var(--neutral-200);
  }

  .btn-primary {
    background: var(--gradient-primary);
    flex: 1;
    font-weight: 600;
    position: relative;
    overflow: hidden;
  }

  .btn-primary::before {
    content: '';
    position: absolute;
    top: 0;
    left: -100%;
    width: 100%;
    height: 100%;
    background: linear-gradient(90deg, transparent, rgba(255, 255, 255, 0.2), transparent);
    transition: left var(--transition-medium);
  }

  .btn-primary:hover::before {
    left: 100%;
  }

  .btn-primary:hover:not(:disabled) {
    background: linear-gradient(135deg, var(--primary-700) 0%, var(--primary-800) 100%);
    transform: translateY(-2px);
    box-shadow: var(--shadow-lg);
  }

  .btn-primary:disabled {
    background: var(--neutral-300);
    color: var(--neutral-500);
    cursor: not-allowed;
    transform: none;
    box-shadow: none;
  }

  .btn-primary:disabled::before {
    display: none;
  }

  .btn-secondary {
    background: white;
    color: var(--neutral-600);
    border: 2px solid var(--neutral-300);
    flex: 0 0 auto;
    font-weight: 500;
    transition: all var(--transition-medium);
  }

  .btn-secondary:hover:not(:disabled) {
    background: var(--neutral-50);
    color: var(--neutral-800);
    border-color: var(--neutral-400);
    transform: translateY(-1px);
    box-shadow: var(--shadow-md);
  }

  .btn-secondary:disabled {
    background: var(--neutral-100);
    color: var(--neutral-400);
    border-color: var(--neutral-200);
    cursor: not-allowed;
  }

  /* 表单状态反馈 */
  .form-group.valid .input {
    border-color: var(--success-500);
    box-shadow: 0 0 0 4px var(--success-100);
  }

  .form-group.valid label::before {
    background: var(--success-500);
  }

  .form-group.valid label {
    color: var(--success-700);
  }

  /* 加载状态 */
  .form-loading {
    opacity: 0.7;
    pointer-events: none;
  }

  .form-loading .input,
  .form-loading .select {
    background: var(--neutral-100);
    cursor: not-allowed;
  }

  /* 表单组交互效果 */
  .form-group:hover label {
    color: var(--primary-500);
  }

  .form-group:hover label::before {
    transform: scale(1.1);
    background: var(--primary-500);
  }

  /* 响应式设计 */
  @media (max-width: 768px) {
    .arithmetic-form {
      gap: var(--spacing-md);
    }

    .button-group {
      flex-direction: column;
      gap: var(--spacing-sm);
    }

    .btn-primary,
    .btn-secondary {
      flex: 1;
    }

    .input,
    .select {
      padding: var(--spacing-sm) var(--spacing-md);
    }
  }
</style>
